//! Names: get them right from context, and keep them right.
//!
//! 1. **Context.** When you start dictating, Voicy reads the window title
//!    ("Priyanka Sharma - WhatsApp") and the text in the field you're typing
//!    into, picks out the names, and hands them to the speech model as
//!    vocabulary for that one dictation. Kept in memory for a few minutes,
//!    never written to disk; password fields and password managers are skipped.
//! 2. **Sound-alike correction.** After recognition, a word that *sounds like*
//!    a known name (from the screen, your dictionary, or a correction you made)
//!    is replaced with it: "Deepack", "Deep ack" and "pushker" all become
//!    "Deepak". This is also how Voicy adapts to how you say things: one
//!    correction covers every way the word gets misheard later.

use once_cell::sync::Lazy;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::AppHandle;

use super::{config, context, learn, store};

/// Context names expire: they belong to the conversation on screen.
const CONTEXT_TTL: Duration = Duration::from_secs(180);
/// Hints beyond this many dilute each other.
const MAX_CONTEXT_NAMES: usize = 25;
const MAX_VOCABULARY: usize = 60;

/// When names were read, and the names.
type Captured = Option<(Instant, Vec<String>)>;
static CONTEXT: Lazy<Mutex<Captured>> = Lazy::new(|| Mutex::new(None));

/// Common words that are capitalized for reasons other than being a name, or
/// that a sound-alike match must never touch.
static COMMON: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        // English function and everyday words
        "the",
        "this",
        "that",
        "these",
        "those",
        "there",
        "their",
        "they",
        "then",
        "than",
        "and",
        "but",
        "for",
        "nor",
        "yet",
        "with",
        "without",
        "from",
        "into",
        "onto",
        "about",
        "above",
        "after",
        "again",
        "against",
        "all",
        "also",
        "any",
        "are",
        "because",
        "been",
        "before",
        "being",
        "below",
        "between",
        "both",
        "can",
        "could",
        "did",
        "does",
        "doing",
        "down",
        "during",
        "each",
        "few",
        "further",
        "had",
        "has",
        "have",
        "having",
        "her",
        "here",
        "hers",
        "him",
        "his",
        "how",
        "its",
        "just",
        "more",
        "most",
        "not",
        "now",
        "off",
        "once",
        "only",
        "other",
        "our",
        "ours",
        "out",
        "over",
        "own",
        "same",
        "she",
        "should",
        "some",
        "such",
        "too",
        "under",
        "until",
        "very",
        "was",
        "were",
        "what",
        "when",
        "where",
        "which",
        "while",
        "who",
        "whom",
        "why",
        "will",
        "would",
        "you",
        "your",
        "yours",
        "yes",
        "okay",
        "hello",
        "hey",
        "dear",
        "thanks",
        "thank",
        "please",
        "regards",
        "best",
        "sure",
        "sorry",
        "great",
        "good",
        "nice",
        "cool",
        "well",
        "let",
        "lets",
        "today",
        "tomorrow",
        "yesterday",
        "morning",
        "evening",
        "night",
        "afternoon",
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
        "new",
        "message",
        "messages",
        "chat",
        "chats",
        "inbox",
        "draft",
        "drafts",
        "sent",
        "reply",
        "forward",
        "subject",
        "meeting",
        "call",
        "team",
        "project",
        "update",
        "note",
        "notes",
        "file",
        "files",
        "document",
        "untitled",
        "home",
        "search",
        "settings",
        "online",
        "typing",
        "last",
        "seen",
        "send",
        "make",
        "take",
        "get",
        "got",
        "give",
        "want",
        "need",
        "know",
        "think",
        "see",
        "look",
        "come",
        "work",
        "time",
        "day",
        "week",
        "month",
        "year",
        "people",
        "thing",
        "things",
        "way",
        "one",
        "two",
        "three",
        "first",
        "next",
        "back",
        "car",
        "push",
        "hub",
        "office",
        "money",
        "price",
        "plan",
        "idea",
        "deck",
        "review",
        // App and brand words that show up in titles
        "whatsapp",
        "telegram",
        "gmail",
        "outlook",
        "mail",
        "slack",
        "teams",
        "microsoft",
        "google",
        "chrome",
        "edge",
        "firefox",
        "brave",
        "safari",
        "notion",
        "zoom",
        "discord",
        "signal",
        "instagram",
        "facebook",
        "messenger",
        "linkedin",
        "twitter",
        "youtube",
        "word",
        "excel",
        "powerpoint",
        "notepad",
        "visual",
        "studio",
        "code",
        "voicy",
        "windows",
        "mac",
        "apple",
        "web",
        "app",
        "desktop",
        "browser",
        "tab",
        "window",
        // Common Hinglish
        "hai",
        "hain",
        "main",
        "mein",
        "kal",
        "aaj",
        "aur",
        "nahi",
        "kya",
        "kyun",
        "kaise",
        "theek",
        "accha",
        "haan",
        "bhai",
        "yaar",
        "abhi",
        "phir",
        "bas",
        "kuch",
        "sab",
    ]
    .into_iter()
    .collect()
});

static CAPITALIZED: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b[A-Z][a-z]{2,}(?:[A-Z][a-z]+)*\b|\b[a-z]+[A-Z][A-Za-z]+\b").unwrap()
});
static WORD: Lazy<Regex> = Lazy::new(|| Regex::new(r"[A-Za-z]+").unwrap());

/// Names in a window title and the text around the cursor, most mentioned
/// first. Capitalized words that are just common words are left out.
pub fn extract_names(title: &str, text: &str) -> Vec<String> {
    let mut counts: HashMap<String, (usize, usize)> = HashMap::new();
    let mut order = 0;
    // The title is the strongest signal (it's who you're talking to), so it
    // counts double; the most recent text (the end of the field) comes next.
    let tail: String = {
        let chars: Vec<char> = text.chars().collect();
        chars[chars.len().saturating_sub(3000)..].iter().collect()
    };
    for (source, weight) in [(title, 2usize), (tail.as_str(), 1)] {
        for m in CAPITALIZED.find_iter(source) {
            let name = m.as_str();
            if COMMON.contains(name.to_lowercase().as_str()) {
                continue;
            }
            let entry = counts.entry(name.to_string()).or_insert((0, order));
            entry.0 += weight;
            order += 1;
        }
    }
    let mut names: Vec<(String, (usize, usize))> = counts.into_iter().collect();
    names.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then(a.1 .1.cmp(&b.1 .1)));
    names
        .into_iter()
        .take(MAX_CONTEXT_NAMES)
        .map(|(n, _)| n)
        .collect()
}

/// Reads the screen context for the dictation that's starting. Runs off the
/// shortcut thread and finishes long before the speech model needs it.
pub fn capture_context(app: AppHandle) {
    if !config::get(&app).context_names {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("voicy-context".into())
        .spawn(move || {
            let fg = context::foreground_app();
            if learn::is_sensitive_app(&fg) || fg.id.contains("voicy") || fg.id.contains("handy") {
                return;
            }
            let text = learn::read_focused_text().unwrap_or_default();
            let names = extract_names(&fg.title, &text);
            *CONTEXT.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), names));
        });
}

/// Names from the screen for the current dictation, if they're fresh.
pub fn context_names() -> Vec<String> {
    CONTEXT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .filter(|(at, _)| at.elapsed() < CONTEXT_TTL)
        .map(|(_, names)| names.clone())
        .unwrap_or_default()
}

/// The speech model's vocabulary hints: your words, then names on screen.
pub fn vocabulary(custom_words: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    custom_words
        .iter()
        .cloned()
        .chain(context_names())
        .filter(|w| seen.insert(w.to_lowercase()))
        .take(MAX_VOCABULARY)
        .collect()
}

/// Everything a misheard word may be corrected to: names on screen, your
/// dictionary words, and the spellings you've taught Voicy.
pub fn known_spellings(app: &AppHandle) -> Vec<String> {
    let mut seen = HashSet::new();
    let custom = crate::settings::get_settings(app).custom_words;
    let learned = store::active_replacements(app)
        .into_iter()
        .map(|r| r.written)
        .filter(|w| w.split_whitespace().count() == 1);
    context_names()
        .into_iter()
        .chain(custom)
        .chain(learned)
        .filter(|w| w.chars().any(char::is_uppercase) && w.chars().all(char::is_alphabetic))
        .filter(|w| seen.insert(w.to_lowercase()))
        .collect()
}

/// A sound-based key that ignores how a name happens to be spelled: vowels
/// after the first letter and silent letters drop out, and sounds that
/// English and Hindi spell several ways collapse ("ph"/"f", "c"/"k", "w"/"v").
pub fn phonetic_key(word: &str) -> String {
    let w: String = word
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect();
    let w = w
        .replace("ph", "f")
        .replace("kh", "k")
        .replace("gh", "g")
        .replace("bh", "b")
        .replace("dh", "d")
        .replace("th", "t")
        .replace("sh", "s")
        .replace("ch", "x")
        .replace("ck", "k")
        .replace(['q', 'c'], "k")
        .replace('z', "j")
        .replace('w', "v");
    let mut key = String::new();
    for (i, ch) in w.chars().enumerate() {
        let vowelish = matches!(ch, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'h');
        if i > 0 && vowelish {
            continue;
        }
        if key.ends_with(ch) {
            continue;
        }
        key.push(ch);
    }
    key
}

fn sounds_like(heard: &str, name: &str) -> bool {
    let (h, n) = (heard.to_lowercase(), name.to_lowercase());
    if h == n || h.len() < 3 || n.len() < 4 {
        return false;
    }
    let (hk, nk) = (phonetic_key(&h), phonetic_key(&n));
    hk.len() >= 3
        && hk == nk
        && h.chars().next() == n.chars().next()
        && strsim::levenshtein(&h, &n) <= (n.len() / 3).max(2)
}

/// Fixes the spelling of names (and other learned words) in `text`.
pub fn correct_names(text: &str, known: &[String]) -> String {
    if known.is_empty() {
        return text.to_string();
    }
    let words: Vec<regex::Match> = WORD.find_iter(text).collect();
    // (start, end, replacement), non-overlapping, left to right.
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let w = words[i];
        let lower = w.as_str().to_lowercase();
        // Exact name, wrong case ("priyanka" → "Priyanka").
        if let Some(name) = known.iter().find(|n| n.to_lowercase() == lower) {
            if name != w.as_str() && !COMMON.contains(lower.as_str()) {
                edits.push((w.start(), w.end(), name.clone()));
            }
            i += 1;
            continue;
        }
        // Two words heard for one ("Deep ack" → "Deepak", "get hub" → "GitHub").
        if let Some(next) = words.get(i + 1) {
            let between = &text[w.end()..next.start()];
            if between == " " {
                let joined = format!("{}{}", w.as_str(), next.as_str());
                if let Some(name) = known
                    .iter()
                    .find(|n| n.to_lowercase() == joined.to_lowercase() || sounds_like(&joined, n))
                {
                    edits.push((w.start(), next.end(), name.clone()));
                    i += 2;
                    continue;
                }
            }
        }
        // One word that sounds like a known name ("Deepack" → "Deepak").
        if !COMMON.contains(lower.as_str()) {
            if let Some(name) = known.iter().find(|n| sounds_like(w.as_str(), n)) {
                edits.push((w.start(), w.end(), name.clone()));
            }
        }
        i += 1;
    }
    let mut out = text.to_string();
    for (start, end, replacement) in edits.into_iter().rev() {
        out.replace_range(start..end, &replacement);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn names_from_a_chat_window() {
        let names = extract_names(
            "Priyanka Sharma - WhatsApp",
            "Hey, did Rahul send the deck? The meeting with Ankit is on Monday. Thanks!",
        );
        assert_eq!(&names[..2], &["Priyanka".to_string(), "Sharma".to_string()]);
        assert!(names.contains(&"Rahul".to_string()));
        assert!(names.contains(&"Ankit".to_string()));
        for common in ["Hey", "The", "Monday", "Thanks", "WhatsApp"] {
            assert!(!names.contains(&common.to_string()), "{common} kept");
        }
    }

    #[test]
    fn phonetic_keys_ignore_spelling() {
        assert_eq!(phonetic_key("Deepak"), phonetic_key("Deepack"));
        assert_eq!(phonetic_key("Priyanka"), phonetic_key("Prianka"));
        assert_eq!(phonetic_key("Shivam"), phonetic_key("Sivam"));
        assert_ne!(phonetic_key("Rahul"), phonetic_key("Rohit"));
    }

    #[test]
    fn misheard_names_are_fixed() {
        let k = known(&["Deepak", "Priyanka", "GitHub", "Ankit"]);
        assert_eq!(
            correct_names("Ask Deepack to call priyanka", &k),
            "Ask Deepak to call Priyanka"
        );
        assert_eq!(
            correct_names("ping Deep ack about it", &k),
            "ping Deepak about it"
        );
        assert_eq!(correct_names("push it to get hub", &k), "push it to GitHub");
        assert_eq!(correct_names("Ankith said yes", &k), "Ankit said yes");
    }

    #[test]
    fn ordinary_words_are_left_alone() {
        let k = known(&["Deepak", "Karan", "Mehta"]);
        assert_eq!(
            correct_names("push the car to the office", &k),
            "push the car to the office"
        );
        assert_eq!(
            correct_names("send the money today", &k),
            "send the money today"
        );
        assert_eq!(correct_names("the plan is done", &k), "the plan is done");
    }
}
