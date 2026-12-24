//! Long dictations at Light and Medium are edited a passage at a time, and
//! the finished passages while you're still talking, so only the last one is
//! left when you stop. These levels keep nearly every word, and writing two
//! hundred of them takes the formatter about two seconds.
//!
//! A passage is cut the same way during and after the recording, so the text
//! doesn't depend on what was ready in time. High rewrites across the whole
//! text and isn't cut; its Light fallback is.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use log::debug;
use once_cell::sync::Lazy;
use regex::Regex;
use tauri::AppHandle;
use tokio::sync::OnceCell;

use super::config::{self, EditLevel};
use super::{context, format, guard, llm, pipeline, rules, store};

/// Shorter dictations are edited in one go.
const LONG: usize = 55;
/// A passage ends at the first good place after this many words.
const PASSAGE: usize = 25;

type Slot = Arc<OnceCell<Option<String>>>;

/// This recording's passages, edited or being edited.
static READY: Lazy<Mutex<HashMap<String, Slot>>> = Lazy::new(Mutex::default);

/// The level `--replay` asked for, instead of the app you're in.
static FORCED: Mutex<Option<EditLevel>> = Mutex::new(None);

pub fn force_level(level: EditLevel) {
    *FORCED.lock().unwrap_or_else(PoisonError::into_inner) = Some(level);
}

/// Forgets the last recording's passages.
pub fn reset() {
    READY.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

fn slot(model: &str, level: EditLevel, names: &[String], text: &str) -> Slot {
    let key = format!("{model}\n{level:?}\n{}\n{text}", names.join(","));
    let mut ready = READY.lock().unwrap_or_else(PoisonError::into_inner);
    Arc::clone(ready.entry(key).or_default())
}

/// Where a list or an email needs the whole text to be laid out.
static WHOLE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?ix)
        ^\s*(?:hi|hey|hello|dear|hii|namaste|good\s+(?:morning|evening|afternoon)|subject)\b
        |\n|:
        |\b(?:first(?:ly)?|pehla|pehle|number\s+one|step\s+one)\b.*\b(?:second(?:ly)?|doosra|dusra|number\s+two|step\s+two|then|phir)\b
        |\b(?:two|three|four|five|six|seven|do|teen|chaar|\d)\s+(?:\w+\s+)?(?:things|points|reasons|options|steps|problems|items|questions|parts|cheezein|kaam|baatein)\b
        |\b(?:agenda|to-?do|list|pros|cons)\b",
    )
    .expect("valid regex")
});

/// A sentence that ends in one of these was cut off by a pause.
const UNFINISHED: &[&str] = &[
    "the", "a", "an", "and", "to", "of", "in", "on", "at", "for", "is", "are", "was", "were",
    "with", "my", "our", "your", "their", "his", "her", "that", "but", "or", "because", "if",
    "when", "which", "very", "so", "as", "from", "by", "than", "be", "ki", "ka", "ke", "ko", "aur",
    "se", "mein", "lekin", "toh", "will", "would", "can", "can't", "won't", "could", "should",
    "don't", "i", "we", "they", "he", "she", "no", "not", "please",
];
/// "Can you" is cut off; "thank you" isn't.
const UNFINISHED_PAIRS: &[&str] = &["can you", "could you", "will you", "would you", "do you"];

/// And one that starts with these belongs to the one before.
const CONTINUES: &[&str] = &[
    "because", "to", "of", "in", "on", "at", "for", "which", "or", "than", "with", "from", "not",
    "that", "kyunki", "ki", "ka", "ke", "ko", "se", "also",
];

/// Whether a pause cut the sentence off after `before` `word`.
pub fn cut_off(before: &str, word: &str) -> bool {
    unfinished(word) || UNFINISHED_PAIRS.contains(&format!("{before} {word}").as_str())
}

/// Whether a sentence can't end in `word`, so a pause cut it off.
pub fn unfinished(word: &str) -> bool {
    UNFINISHED.contains(&word)
}

fn bare(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

/// The passages of `text`, in order; the whole text when it's short or has
/// to be read as a whole.
pub fn split(text: &str) -> Vec<&str> {
    if text.split_whitespace().count() < LONG || WHOLE.is_match(text) {
        return vec![text];
    }
    static END: Lazy<Regex> = Lazy::new(|| Regex::new(r"[.?!]\s+").expect("valid regex"));
    let mut out = Vec::new();
    let (mut from, mut sentence) = (0, 0);
    for end in END.find_iter(text) {
        let (before, after) = (&text[sentence..end.start()], &text[end.end()..]);
        sentence = end.end();
        if text[from..end.start()].split_whitespace().count() < PASSAGE {
            continue;
        }
        let next = after.split(['.', '?', '!']).next().unwrap_or_default();
        let last = before.split_whitespace().last().map(bare);
        let starts = |s: &str| s.split_whitespace().take(2).map(bare).collect::<Vec<_>>();
        let whole = |s: &str| s.split_whitespace().count() >= 4;
        if whole(before)
            && whole(next)
            && last.is_some_and(|w| !unfinished(&w))
            && starts(next)
                .first()
                .is_some_and(|w| !CONTINUES.contains(&w.as_str()))
            // "What we need is. What we need is people."
            && starts(before) != starts(next)
            && !guard::starts_by_correcting(after)
        {
            out.push(&text[from..=end.start()]);
            from = end.end();
        }
    }
    if from < text.len() {
        out.push(&text[from..]);
    }
    out
}

async fn edit(base: &str, model: &str, text: &str, level: EditLevel, names: &[String]) -> Slot {
    let slot = slot(model, level, names, text);
    slot.get_or_init(|| async {
        if text.split_whitespace().count() < format::MIN_WORDS {
            return None;
        }
        format::run_whole(base, model, text, level, names).await.0
    })
    .await;
    slot
}

/// Edits each passage and puts them back together. None when `text` isn't
/// long enough to cut, or when no passage could be edited.
pub async fn run(
    base: &str,
    model: &str,
    text: &str,
    level: EditLevel,
    names: &[String],
) -> Option<String> {
    let parts = split(text);
    if parts.len() < 2 {
        return None;
    }
    let mut any = false;
    let mut out = String::new();
    for part in parts {
        let slot = edit(base, model, part, level, names).await;
        let edited = slot.get().and_then(Option::as_deref);
        any |= edited.is_some();
        // A passage that fails the meaning check keeps its own words; the
        // rest of the dictation is still edited.
        let edited = edited.unwrap_or(part).trim();
        if !out.is_empty() && !edited.is_empty() {
            let list = |s: Option<&str>| {
                s.is_some_and(|l| {
                    l.starts_with("- ") || l.starts_with(|c: char| c.is_ascii_digit())
                })
            };
            let breaks = out.contains('\n') && list(out.lines().last()) || edited.contains('\n');
            out.push_str(if breaks { "\n\n" } else { " " });
        }
        out.push_str(edited);
    }
    any.then_some(out)
}

/// Edits the finished passages of a recording that is still going. `heard`
/// is everything transcribed so far.
pub fn ahead(app: &AppHandle, heard: String) {
    if heard.split_whitespace().count() < LONG {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let cfg = config::get(&app);
        if !cfg.smart_cleanup || !cfg.smart_format {
            return;
        }
        let forced = *FORCED.lock().unwrap_or_else(PoisonError::into_inner);
        let level = match forced.unwrap_or_else(|| {
            context::edit_level_for(&cfg.edit_levels, context::foreground_app().category())
        }) {
            EditLevel::None => return,
            // What High falls back to.
            EditLevel::High if !guard::hinglish(&heard) => EditLevel::Light,
            EditLevel::High => EditLevel::Medium,
            level => level,
        };
        if !llm::known_status(&cfg).await.format_model {
            return;
        }
        let text = rules::run(&heard, cfg.remove_fillers, cfg.voice_commands);
        let names = pipeline::format_names(&app, &store::active_replacements(&app));
        let mut parts = split(&text);
        // The last one may still grow.
        parts.pop();
        for part in &parts {
            edit(&cfg.ollama_url, format::MODEL, part, level, &names).await;
        }
        debug!("{} passages edited while recording", parts.len());
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG_TEXT: &str = "I spoke to the landlord this morning and he said the water problem will be fixed by Friday. He also said the lift is getting repaired next week. I told him that we can't wait that long because my parents are coming on Sunday. He promised to send someone tomorrow. Let's see if he really does it, last time he promised the same thing and nobody came for ten days.";

    #[test]
    fn long_text_is_cut_between_sentences() {
        let parts = split(LONG_TEXT);
        assert!(parts.len() >= 2, "{parts:?}");
        assert_eq!(parts.join(" "), LONG_TEXT);
        assert!(parts.iter().all(|p| p.ends_with('.')));
    }

    #[test]
    fn what_was_cut_while_talking_stays_cut() {
        let all = split(LONG_TEXT);
        for (at, _) in LONG_TEXT.match_indices(". ") {
            let mut early = split(&LONG_TEXT[..=at]);
            early.pop();
            assert_eq!(early[..], all[..early.len()]);
        }
    }

    #[test]
    fn lists_emails_and_short_texts_stay_whole() {
        for text in [
            "Call me when you're home.".to_string(),
            format!("Hi Priya, {LONG_TEXT}"),
            format!("There are three things to do. {LONG_TEXT}"),
        ] {
            assert_eq!(split(&text).len(), 1);
        }
    }

    #[test]
    fn a_correction_stays_with_what_it_corrects() {
        let text = LONG_TEXT.replace("He promised", "No wait, he promised");
        assert!(split(&text).iter().all(|p| !p.starts_with("No wait")));
        let text = LONG_TEXT.replace("next week.", "the.");
        assert!(split(&text).iter().all(|p| !p.ends_with("the.")));
    }
}
