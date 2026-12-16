//! Voicy's local memory (`voicy.db`): learned and manual replacements,
//! snippets, your own edits (for few-shot cleanup), per-app habits and usage
//! counters. Nothing here ever leaves the machine.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::sync::{Mutex, OnceLock};
use tauri::AppHandle;

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct Replacement {
    pub id: i64,
    /// What the speech model wrote.
    pub heard: String,
    /// What you want instead.
    pub written: String,
    /// "manual" or "learned".
    pub source: String,
    /// Times Voicy saw you make this correction.
    pub seen: i64,
    /// Learned entries start inactive until confirmed (seen twice, or a name).
    pub active: bool,
    /// Times it has fixed a dictation since.
    pub hits: i64,
    pub created: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct Snippet {
    pub id: i64,
    /// Spoken trigger, e.g. "my address".
    pub trigger: String,
    /// What gets typed instead.
    pub expansion: String,
    pub created: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct EditPair {
    pub pasted: String,
    pub edited: String,
    pub app: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, Type)]
pub struct LearningStats {
    pub dictations: i64,
    pub words: i64,
    pub ai_cleanups: i64,
    pub rules_only: i64,
    pub corrections_seen: i64,
    pub words_learned: i64,
    pub pending_words: i64,
    pub snippets: i64,
    pub apps_with_habits: i64,
}

fn conn_cell() -> &'static Mutex<Option<Connection>> {
    static CELL: OnceLock<Mutex<Option<Connection>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(None))
}

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS replacements (
    id INTEGER PRIMARY KEY,
    heard TEXT NOT NULL UNIQUE COLLATE NOCASE,
    written TEXT NOT NULL,
    source TEXT NOT NULL DEFAULT 'manual',
    seen INTEGER NOT NULL DEFAULT 1,
    active INTEGER NOT NULL DEFAULT 1,
    hits INTEGER NOT NULL DEFAULT 0,
    created INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS snippets (
    id INTEGER PRIMARY KEY,
    trigger TEXT NOT NULL UNIQUE COLLATE NOCASE,
    expansion TEXT NOT NULL,
    created INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS edits (
    id INTEGER PRIMARY KEY,
    pasted TEXT NOT NULL,
    edited TEXT NOT NULL,
    app TEXT NOT NULL,
    created INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS habits (
    app TEXT NOT NULL,
    key TEXT NOT NULL,
    n INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (app, key)
);
CREATE TABLE IF NOT EXISTS counters (
    key TEXT PRIMARY KEY,
    n INTEGER NOT NULL DEFAULT 0
);
"#;

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Runs `f` with the open database, opening it on first use.
fn with_db<T>(
    app: &AppHandle,
    f: impl FnOnce(&Connection) -> rusqlite::Result<T>,
) -> Result<T, String> {
    let mut guard = conn_cell().lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        let dir = crate::portable::app_data_dir(app).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let conn = Connection::open(dir.join("voicy.db")).map_err(|e| e.to_string())?;
        conn.execute_batch(SCHEMA).map_err(|e| e.to_string())?;
        *guard = Some(conn);
    }
    let conn = guard.as_ref().expect("opened above");
    f(conn).map_err(|e| e.to_string())
}

/// Same as [`with_db`] for an in-memory database, used by tests.
#[cfg(test)]
pub fn open_test_db() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(SCHEMA).unwrap();
    conn
}

// ---------------------------------------------------------------------------
// Replacements
// ---------------------------------------------------------------------------

fn row_to_replacement(r: &rusqlite::Row) -> rusqlite::Result<Replacement> {
    Ok(Replacement {
        id: r.get(0)?,
        heard: r.get(1)?,
        written: r.get(2)?,
        source: r.get(3)?,
        seen: r.get(4)?,
        active: r.get::<_, i64>(5)? != 0,
        hits: r.get(6)?,
        created: r.get(7)?,
    })
}

pub fn list_replacements(app: &AppHandle) -> Result<Vec<Replacement>, String> {
    with_db(app, |c| {
        let mut st = c.prepare(
            "SELECT id, heard, written, source, seen, active, hits, created
             FROM replacements ORDER BY active DESC, created DESC",
        )?;
        let rows = st.query_map([], row_to_replacement)?;
        rows.collect()
    })
}

pub fn active_replacements(app: &AppHandle) -> Vec<Replacement> {
    list_replacements(app)
        .map(|all| all.into_iter().filter(|r| r.active).collect())
        .unwrap_or_default()
}

pub fn add_manual_replacement(app: &AppHandle, heard: &str, written: &str) -> Result<(), String> {
    with_db(app, |c| {
        c.execute(
            "INSERT INTO replacements (heard, written, source, seen, active, created)
             VALUES (?1, ?2, 'manual', 1, 1, ?3)
             ON CONFLICT(heard) DO UPDATE SET written = excluded.written,
                 source = 'manual', active = 1",
            params![heard.trim(), written.trim(), now()],
        )
        .map(|_| ())
    })
}

/// Records a correction you made. Returns true when it just became active.
pub fn observe_correction(
    app: &AppHandle,
    heard: &str,
    written: &str,
    activate_now: bool,
) -> Result<bool, String> {
    with_db(app, |c| {
        observe_correction_in(c, heard, written, activate_now)
    })
}

pub(crate) fn observe_correction_in(
    c: &Connection,
    heard: &str,
    written: &str,
    activate_now: bool,
) -> rusqlite::Result<bool> {
    let existing: Option<(i64, String, i64, i64)> = c
        .query_row(
            "SELECT id, written, seen, active FROM replacements WHERE heard = ?1",
            params![heard],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    match existing {
        None => {
            c.execute(
                "INSERT INTO replacements (heard, written, source, seen, active, created)
                 VALUES (?1, ?2, 'learned', 1, ?3, ?4)",
                params![heard, written, activate_now as i64, now()],
            )?;
            Ok(activate_now)
        }
        Some((id, prev, seen, active)) => {
            if prev != written {
                // You corrected it differently this time: follow the latest.
                c.execute(
                    "UPDATE replacements SET written = ?2, seen = 1, active = ?3 WHERE id = ?1",
                    params![id, written, activate_now as i64],
                )?;
                return Ok(activate_now);
            }
            let becomes_active = active == 0 && (seen + 1 >= 2 || activate_now);
            c.execute(
                "UPDATE replacements SET seen = seen + 1,
                     active = CASE WHEN ?2 THEN 1 ELSE active END WHERE id = ?1",
                params![id, becomes_active],
            )?;
            Ok(becomes_active)
        }
    }
}

pub fn count_hit(app: &AppHandle, id: i64) {
    let _ = with_db(app, |c| {
        c.execute(
            "UPDATE replacements SET hits = hits + 1 WHERE id = ?1",
            params![id],
        )
    });
}

pub fn delete_replacement(app: &AppHandle, id: i64) -> Result<(), String> {
    with_db(app, |c| {
        c.execute("DELETE FROM replacements WHERE id = ?1", params![id])
            .map(|_| ())
    })
}

// ---------------------------------------------------------------------------
// Snippets
// ---------------------------------------------------------------------------

pub fn list_snippets(app: &AppHandle) -> Result<Vec<Snippet>, String> {
    with_db(app, |c| {
        let mut st =
            c.prepare("SELECT id, trigger, expansion, created FROM snippets ORDER BY trigger")?;
        let rows = st.query_map([], |r| {
            Ok(Snippet {
                id: r.get(0)?,
                trigger: r.get(1)?,
                expansion: r.get(2)?,
                created: r.get(3)?,
            })
        })?;
        rows.collect()
    })
}

pub fn add_snippet(app: &AppHandle, trigger: &str, expansion: &str) -> Result<(), String> {
    with_db(app, |c| {
        c.execute(
            "INSERT INTO snippets (trigger, expansion, created) VALUES (?1, ?2, ?3)
             ON CONFLICT(trigger) DO UPDATE SET expansion = excluded.expansion",
            params![trigger.trim(), expansion, now()],
        )
        .map(|_| ())
    })
}

pub fn delete_snippet(app: &AppHandle, id: i64) -> Result<(), String> {
    with_db(app, |c| {
        c.execute("DELETE FROM snippets WHERE id = ?1", params![id])
            .map(|_| ())
    })
}

// ---------------------------------------------------------------------------
// Edits (few-shot memory) and habits
// ---------------------------------------------------------------------------

pub fn record_edit(app: &AppHandle, pasted: &str, edited: &str, app_id: &str) {
    let _ = with_db(app, |c| {
        c.execute(
            "INSERT INTO edits (pasted, edited, app, created) VALUES (?1, ?2, ?3, ?4)",
            params![pasted, edited, app_id, now()],
        )?;
        // Keep the most recent 2000; older ones add little.
        c.execute(
            "DELETE FROM edits WHERE id NOT IN (SELECT id FROM edits ORDER BY id DESC LIMIT 2000)",
            [],
        )
        .map(|_| ())
    });
}

/// The past edits most similar to `text` (word overlap), for few-shot prompts.
pub fn similar_edits(app: &AppHandle, text: &str, n: usize) -> Vec<EditPair> {
    let all: Vec<EditPair> = with_db(app, |c| {
        let mut st =
            c.prepare("SELECT pasted, edited, app FROM edits ORDER BY id DESC LIMIT 400")?;
        let rows = st.query_map([], |r| {
            Ok(EditPair {
                pasted: r.get(0)?,
                edited: r.get(1)?,
                app: r.get(2)?,
            })
        })?;
        rows.collect()
    })
    .unwrap_or_default();
    rank_similar(all, text, n)
}

pub(crate) fn rank_similar(all: Vec<EditPair>, text: &str, n: usize) -> Vec<EditPair> {
    use std::collections::HashSet;
    let words = |s: &str| -> HashSet<String> {
        s.split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.len() > 2)
            .map(|w| w.to_lowercase())
            .collect()
    };
    let query = words(text);
    if query.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(f32, EditPair)> = all
        .into_iter()
        .filter_map(|e| {
            let w = words(&e.pasted);
            let overlap = w.intersection(&query).count() as f32;
            (overlap > 0.0).then(|| (overlap / (w.len().max(1) as f32).sqrt(), e))
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scored.into_iter().take(n).map(|(_, e)| e).collect()
}

pub fn bump_habit(app: &AppHandle, app_id: &str, key: &str) {
    let _ = with_db(app, |c| {
        c.execute(
            "INSERT INTO habits (app, key, n) VALUES (?1, ?2, 1)
             ON CONFLICT(app, key) DO UPDATE SET n = n + 1",
            params![app_id, key],
        )
        .map(|_| ())
    });
}

pub fn habit(app: &AppHandle, app_id: &str, key: &str) -> i64 {
    with_db(app, |c| {
        c.query_row(
            "SELECT n FROM habits WHERE app = ?1 AND key = ?2",
            params![app_id, key],
            |r| r.get(0),
        )
        .optional()
        .map(|v| v.unwrap_or(0))
    })
    .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Counters and stats
// ---------------------------------------------------------------------------

pub fn bump(app: &AppHandle, key: &str, by: i64) {
    let _ = with_db(app, |c| {
        c.execute(
            "INSERT INTO counters (key, n) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET n = n + ?2",
            params![key, by],
        )
        .map(|_| ())
    });
}

pub fn stats(app: &AppHandle) -> LearningStats {
    with_db(app, |c| {
        let counter = |k: &str| -> rusqlite::Result<i64> {
            c.query_row("SELECT n FROM counters WHERE key = ?1", params![k], |r| {
                r.get(0)
            })
            .optional()
            .map(|v| v.unwrap_or(0))
        };
        let count = |sql: &str| -> rusqlite::Result<i64> { c.query_row(sql, [], |r| r.get(0)) };
        Ok(LearningStats {
            dictations: counter("dictations")?,
            words: counter("words")?,
            ai_cleanups: counter("ai_cleanups")?,
            rules_only: counter("rules_only")?,
            corrections_seen: counter("corrections_seen")?,
            words_learned: count(
                "SELECT COUNT(*) FROM replacements WHERE source = 'learned' AND active = 1",
            )?,
            pending_words: count(
                "SELECT COUNT(*) FROM replacements WHERE source = 'learned' AND active = 0",
            )?,
            snippets: count("SELECT COUNT(*) FROM snippets")?,
            apps_with_habits: count("SELECT COUNT(DISTINCT app) FROM habits")?,
        })
    })
    .unwrap_or_default()
}

/// Forgets everything learned (keeps manual replacements and snippets).
pub fn reset_learning(app: &AppHandle) -> Result<(), String> {
    with_db(app, |c| {
        c.execute_batch(
            "DELETE FROM replacements WHERE source = 'learned';
             DELETE FROM edits; DELETE FROM habits;
             DELETE FROM counters WHERE key = 'corrections_seen';",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learned_word_activates_on_second_sighting() {
        let c = open_test_db();
        assert!(!observe_correction_in(&c, "get hub", "GitHub", false).unwrap());
        assert!(observe_correction_in(&c, "get hub", "GitHub", false).unwrap());
    }

    #[test]
    fn names_activate_immediately() {
        let c = open_test_db();
        assert!(observe_correction_in(&c, "deepack", "Deepak", true).unwrap());
    }

    #[test]
    fn a_different_correction_replaces_the_old_one() {
        let c = open_test_db();
        observe_correction_in(&c, "kal", "call", false).unwrap();
        observe_correction_in(&c, "kal", "kal", false).unwrap();
        let written: String = c
            .query_row(
                "SELECT written FROM replacements WHERE heard='kal'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(written, "kal");
    }

    #[test]
    fn similar_edits_rank_by_overlap() {
        let all = vec![
            EditPair {
                pasted: "send the invoice today".into(),
                edited: "x".into(),
                app: "a".into(),
            },
            EditPair {
                pasted: "meeting with deepak tomorrow".into(),
                edited: "y".into(),
                app: "a".into(),
            },
        ];
        let top = rank_similar(all, "schedule a meeting with Deepak", 1);
        assert_eq!(top[0].edited, "y");
    }
}
