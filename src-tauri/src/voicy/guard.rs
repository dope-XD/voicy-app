//! Meaning check: the formatter may reword what you said as much as the edit
//! level allows, but never change what it says. Its text is thrown away (and
//! the rules-only text used) when a number, name, date, negation or limit
//! ("only", "unless", "probably") is lost or changed, when something is
//! added, when the language changes, or when a point is dropped.
//!
//! One thing may go missing: what you took back yourself ("at 5, no wait, 6").

use std::collections::{BTreeSet, HashSet};

use once_cell::sync::Lazy;
use regex::Regex;

use super::config::EditLevel;

/// How far the wording may move at each level.
struct Limits {
    /// Share of your meaningful words that must still be there.
    kept: f32,
    /// New meaningful words allowed: `new_base` plus one per `new_per` words.
    new_base: usize,
    new_per: usize,
    /// Longest stretch of meaningful words that may vanish in a row.
    gap: usize,
}

fn limits(level: EditLevel) -> Limits {
    match level {
        EditLevel::None | EditLevel::Light => Limits {
            kept: 0.8,
            new_base: 1,
            new_per: 20,
            gap: 3,
        },
        EditLevel::Medium => Limits {
            kept: 0.68,
            new_base: 2,
            new_per: 12,
            gap: 4,
        },
        EditLevel::High => Limits {
            kept: 0.52,
            new_base: 3,
            new_per: 6,
            gap: 4,
        },
    }
}

/// Word families a grammar fix moves between: irregular verb forms,
/// auxiliaries and their contractions, and pronoun case.
const FAMILIES: &[&[&str]] = &[
    &[
        "be", "am", "is", "are", "was", "were", "been", "being", "isn't", "aren't", "wasn't",
        "weren't", "i'm", "you're", "we're", "they're", "he's", "she's", "it's", "that's",
        "there's",
    ],
    &[
        "have", "has", "had", "having", "haven't", "hasn't", "hadn't", "i've", "we've", "they've",
        "you've", "of",
    ],
    &[
        "do", "does", "did", "done", "doing", "don't", "doesn't", "didn't", "dont", "doesnt",
        "didnt",
    ],
    &[
        "will", "would", "won't", "wouldn't", "shall", "should", "i'll", "we'll", "they'll",
        "you'll", "i'd", "we'd",
    ],
    &[
        "can", "could", "can't", "cannot", "couldn't", "may", "might",
    ],
    &["go", "goes", "went", "gone", "going"],
    &["come", "comes", "came", "coming"],
    &["say", "says", "said"],
    &["make", "makes", "made"],
    &["take", "takes", "took", "taken"],
    &["get", "gets", "got", "gotten"],
    &["see", "sees", "saw", "seen"],
    &["know", "knows", "knew", "known"],
    &["think", "thinks", "thought"],
    &["tell", "tells", "told"],
    &["give", "gives", "gave", "given"],
    &["find", "finds", "found"],
    &["buy", "buys", "bought"],
    &["bring", "brings", "brought"],
    &["write", "writes", "wrote", "written"],
    &["speak", "speaks", "spoke", "spoken"],
    &["run", "runs", "ran"],
    &["eat", "eats", "ate", "eaten"],
    &["send", "sends", "sent"],
    &["leave", "leaves", "left"],
    &["meet", "meets", "met"],
    &["pay", "pays", "paid"],
    &["keep", "keeps", "kept"],
    &["feel", "feels", "felt"],
    &["hear", "hears", "heard"],
    &["begin", "begins", "began", "begun"],
    &["break", "breaks", "broke", "broken"],
    &["choose", "chooses", "chose", "chosen"],
    &["drive", "drives", "drove", "driven"],
    &["forget", "forgets", "forgot", "forgotten"],
    &["teach", "teaches", "taught"],
    &["catch", "catches", "caught"],
    &["spend", "spends", "spent"],
    &["lose", "loses", "lost"],
    &["sit", "sits", "sat"],
    &["stand", "stands", "stood"],
    &["i", "me", "my", "mine", "myself"],
    &["he", "him", "his", "himself"],
    &["she", "her", "hers", "herself"],
    &["we", "us", "our", "ours"],
    &["they", "them", "their", "theirs", "there", "they're"],
    &["you", "your", "yours", "you're"],
    &["it", "its", "it's"],
    &["this", "these"],
    &["that", "those"],
    &["since", "for", "from"],
    &["a", "an", "the"],
];

fn same_family(a: &str, b: &str) -> bool {
    FAMILIES.iter().any(|f| f.contains(&a) && f.contains(&b))
}

/// Common Hindi words written in Latin letters.
const HINGLISH: &[&str] = &[
    // Words that are also English ("the", "to", "main", "par", "ho") are left
    // out, so English is never mistaken for Hinglish.
    "hai", "hain", "hoon", "hun", "tha", "thi", "mein", "mai", "hum", "tum", "aap", "kal", "aaj",
    "aur", "phir", "nahi", "nahin", "kya", "kyun", "kaise", "kab", "kahan", "ka", "ki", "ke", "ko",
    "se", "pe", "bhi", "toh", "yeh", "ye", "woh", "wo", "raha", "rahi", "rahe", "karna", "karunga",
    "karungi", "karenge", "karo", "kar", "gaya", "gayi", "diya", "liya", "kiya", "hoga", "hogi",
    "jana", "aana", "accha", "theek", "bahut", "kuch", "sab", "abhi", "mujhe", "tujhe", "humein",
    "unhone", "maine", "yaar", "bhai", "na", "lagta", "lagti", "chahiye", "sakta", "sakti", "wala",
    "wali", "baje", "din", "raat",
];

/// Words that carry no fact: articles, auxiliaries, connectors, fillers.
const STOP: &[&str] = &[
    "a",
    "an",
    "the",
    "and",
    "or",
    "but",
    "so",
    "to",
    "of",
    "in",
    "on",
    "at",
    "for",
    "with",
    "by",
    "from",
    "as",
    "is",
    "am",
    "are",
    "was",
    "were",
    "be",
    "been",
    "being",
    "it",
    "its",
    "it's",
    "that",
    "this",
    "these",
    "those",
    "there",
    "there's",
    "that's",
    "i",
    "i'm",
    "i've",
    "i'll",
    "i'd",
    "me",
    "my",
    "we",
    "we're",
    "we've",
    "we'll",
    "us",
    "our",
    "you",
    "you're",
    "you've",
    "you'll",
    "your",
    "he",
    "he's",
    "him",
    "his",
    "she",
    "she's",
    "her",
    "they",
    "they're",
    "they've",
    "their",
    "them",
    "have",
    "has",
    "had",
    "do",
    "does",
    "did",
    "will",
    "would",
    "can",
    "could",
    "should",
    "shall",
    "may",
    "might",
    "must",
    "not",
    "no",
    "don't",
    "doesn't",
    "didn't",
    "isn't",
    "aren't",
    "wasn't",
    "weren't",
    "can't",
    "cannot",
    "won't",
    "wouldn't",
    "haven't",
    "hasn't",
    "hadn't",
    "shouldn't",
    "couldn't",
    "um",
    "uh",
    "umm",
    "uhm",
    "er",
    "erm",
    "ah",
    "hmm",
    "like",
    "just",
    "actually",
    "basically",
    "okay",
    "ok",
    "well",
    "yeah",
    "yes",
    "right",
    "know",
    "mean",
    "sort",
    "kind",
    "really",
    "very",
    "honestly",
    "literally",
    "also",
    "too",
    "then",
    "now",
    "when",
    "if",
    "because",
    "which",
    "who",
    "what",
    "how",
    "where",
    "why",
    "while",
    "than",
    "want",
    "wanted",
    "think",
    "feel",
    "guess",
    "say",
    "said",
    "saying",
    "told",
    "thing",
    "things",
    "going",
    "go",
    "get",
    "got",
    "lot",
    "bit",
    "much",
    "please",
    "hey",
    "hi",
    "maybe",
    "probably",
    "only",
    "even",
    "still",
    "already",
    "some",
    "any",
    "all",
    "one",
    "here",
    "here's",
    "let",
    "let's",
    "lets",
    "about",
    "up",
    "out",
    "over",
    "way",
    "whatever",
    "something",
    "anything",
    "everything",
    "everyone",
    "sorry",
    "wait",
    "good",
    "come",
    "comes",
    "see",
    "look",
    "make",
    "makes",
    "made",
    "take",
    "need",
    "needs",
    "thats",
    "im",
    "dont",
    "hai",
    "hain",
    "toh",
    "na",
    "ki",
    "ka",
    "ke",
    "ko",
    "se",
    "pe",
    "mein",
    "main",
    "yaar",
    "matlab",
    "haan",
    "aur",
    "bhi",
    "hi",
    "ye",
    "yeh",
    "woh",
    "wo",
    "ho",
    "tha",
    "thi",
    "kya",
    "arre",
    "ek",
    "raha",
    "rahi",
    "rahe",
    "gaya",
    "gayi",
    "abhi",
    "nahi",
    "mat",
    "baat",
    "usne",
    "unhone",
    "maine",
    "hoon",
    // What people say to mark a list or an order.
    "first",
    "firstly",
    "second",
    "secondly",
    "third",
    "thirdly",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "number",
    "step",
    "point",
    "bullet",
    "finally",
    "lastly",
    "next",
    "last",
    "after",
    "before",
    "plus",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "pehla",
    "pehle",
    "pehli",
    "dusra",
    "doosra",
    "dusri",
    "doosri",
    "teesra",
    "teesri",
    "chautha",
    "paanchva",
    "do",
    "teen",
    "chaar",
    "paanch",
    "phir",
    "uske",
    "baad",
    "colon",
    "comma",
    "period",
    "stop",
    "few",
    "following",
    "eleven",
    "twelve",
];

const NEGATIVE: &[&str] = &[
    "not", "no", "never", "nothing", "nobody", "none", "neither", "nor", "cannot", "without",
    "nahi", "nahin", "mat", "dont", "didnt", "doesnt", "cant", "wont", "isnt", "wasnt", "arent",
    "werent", "havent", "hasnt", "shouldnt", "couldnt", "wouldnt", "unable",
];

const NUMBER_WORDS: &[&str] = &[
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    "eleven", "twelve",
];

const ORDINALS: &[&str] = &[
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth",
];

/// After a number these only announce a list ("three things: ...").
const COUNTED: &[&str] = &[
    "things",
    "options",
    "problems",
    "issues",
    "concerns",
    "questions",
    "comments",
    "points",
    "reasons",
    "changes",
    "tasks",
    "steps",
    "cheezein",
    "kaam",
    "more",
    "small",
    "of",
];

/// Limits and doubts. Each group must still be there in some form: the first
/// list triggers it, the second says what counts as keeping it.
const HEDGES: &[(&[&str], &[&str])] = &[
    (
        &["maybe", "might", "perhaps", "possibly", "shayad"],
        &[
            "maybe",
            "might",
            "perhaps",
            "possibly",
            "may",
            "could",
            "shayad",
            "probably",
            "or",
            "either",
            "should we",
            "would",
            "can we",
            "think",
            "not sure",
            "around",
            "let's",
            "leaning",
            "between",
        ],
    ),
    (
        &["probably", "most likely"],
        &[
            "probably", "likely", "doubt", "should", "think", "maybe", "might",
        ],
    ),
    (
        &["only", "sirf"],
        &[
            "only",
            "just",
            "except",
            "unless",
            "sirf",
            "bas",
            "hi",
            "until",
            "no other",
            "nobody else",
        ],
    ),
    (
        &["unless", "except"],
        &["unless", "except", "only", "if", "without", "not"],
    ),
    (&["almost", "nearly"], &["almost", "nearly", "just under"]),
    (&["at least"], &["at least", "minimum", "or more"]),
    // "I was going to call" isn't "I called".
    (
        &["was going to", "were going to"],
        &[
            "going to",
            "planned",
            "planning",
            "meant to",
            "wanted to",
            "intended",
            "supposed to",
            "about to",
            "would have",
        ],
    ),
    (
        &["mostly", "mainly"],
        &[
            "mostly",
            "mainly",
            "largely",
            "primarily",
            "most",
            "chiefly",
            "especially",
            "usually",
            "main",
        ],
    ),
    (
        &["usually", "sometimes", "often"],
        &[
            "usually",
            "sometimes",
            "often",
            "mostly",
            "normally",
            "generally",
            "occasionally",
            "at times",
            "tends to",
        ],
    ),
    (
        &["if", "agar"],
        &[
            "if",
            "whether",
            "when",
            "unless",
            "once",
            "otherwise",
            "in case",
            "as long as",
            "agar",
            "toh",
            "could",
            "would",
            "can",
            "depending",
            "is",
            "are",
            "do",
            "does",
            "should",
            "until",
            "may",
            "for",
        ],
    ),
    (
        &["not sure", "might be wrong"],
        &[
            "not sure",
            "unsure",
            "don't know",
            "might",
            "maybe",
            "not certain",
            "can't decide",
            "around",
            "don't remember",
        ],
    ),
];

/// "no wait", "sorry", "scratch that": the words before it were taken back.
static TAKEN_BACK: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?ix)
        \b(?:no\s*,?\s*wait|wait\s*,?\s*(?:no|what|that's|is)|oh\s*,?\s*wait|(?:oh\s+|no\s+)?sorry(?:\s*,?\s*i\s+mean)?|i\s+mean|i\s+meant
        |scratch\s+that|forget\s+(?:it|that)|let\s+me\s+(?:rephrase|start\s+again)|or\s+rather|or\s+no|correction
        |my\s+bad|you\s+know\s+what|hold\s+on|on\s+second\s+thought|that's\s+the\s+old|that's\s+too
        |let's\s+say|more\s+like|or\s+is\s+it|or\s+wait
        |nahi\s*,?\s+nahi|arr?e\s+nahi|nahi\s+yaar|nahi\s+ruko|ruko|galti\s+se)\b
        |(?:[,.?]\s*|\b(?:hmm|uh|um|oh)\s*,?\s*)(?:hmm\s*,?\s*)?
         (?:(?:actually|matlab|wait)(?:\s*,?\s*(?:no|nahi)\b)?|but\s+no\s*,|make\s+(?:it|that)\s+\d|well\s*,?\s*not|(?:no|nope|nahi)\s*(?:,|it\s+(?:is|was)\b|(?:not|actually|make|i|it's|its|let's|the|at|on|in|from|as|to|that's|he|she|don't)\b|\d|(?-i:\p{Lu})))
        |\bactually\s+(?:no\b|not\b|make\b|let's\b|\d|(?:mon|tues|wednes|thurs|fri|satur|sun)day)
        |\b(?:\d+|(?:mon|tues|wednes|thurs|fri|satur|sun)day)\s+(?:no|nahi)\s+\w
        |\bno\s+(?:one|two|three|four|five|six|seven|eight|nine|ten)\b",
    )
    .expect("valid regex")
});

/// "Sorry about that", "sorry I'm late" and a sentence that starts "I mean"
/// take nothing back.
fn takes_back(text: &str, m: &regex::Match) -> bool {
    let cue = m.as_str().to_lowercase();
    let rest = text[m.end()..].trim_start().to_lowercase();
    let next = rest
        .trim_start_matches([',', '.', ' '])
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .next()
        .unwrap_or_default();
    let before = text[..m.start()].trim_end();
    if before.is_empty() {
        return false;
    }
    if cue.ends_with("sorry") {
        return !matches!(
            next,
            "about"
                | "for"
                | "to"
                | "i"
                | "i'm"
                | "that"
                | "we"
                | "if"
                | "but"
                | "guys"
                | "bro"
                | ""
        );
    }
    if cue == "i mean" {
        // ", I mean" between two values, not "I mean, the rooms are big".
        return before.ends_with(',') && !rest.starts_with(',');
    }
    true
}

/// A word that still shows the change of mind.
fn takes_back_word(w: &str) -> bool {
    matches!(
        w,
        "no" | "nahi" | "sorry" | "wait" | "actually" | "or" | "correction"
    )
}

static LEANING_ONLY: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)\s+only(\s*[.,?!]|\s*$)").expect("valid regex"));
static NUMBER: Lazy<Regex> = Lazy::new(|| Regex::new(r"\d+(?:[.,:]\d+)*").expect("valid regex"));
static LIST_MARK: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^[ \t]*(?:\d+[.)]|[-\u{2022}*])[ \t]+").expect("valid regex"));

struct Word {
    lower: String,
    /// Capitalized in the middle of a sentence: a name, most likely.
    name: bool,
    /// The speaker took it back (see [`TAKEN_BACK`]).
    taken_back: bool,
}

/// Whether `text` opens by taking back what came before it.
pub fn starts_by_correcting(text: &str) -> bool {
    TAKEN_BACK
        .find_iter(text)
        .take_while(|m| m.start() < 20)
        .any(|m| takes_back(text, &m))
}

fn scan(text: &str) -> Vec<Word> {
    // (start, end) of what each "no wait" takes back: from the start of the
    // previous sentence up to it, and "not Vikram" right after it.
    // "Gate 2, no gate 5" and "teen plate, nahi char plate" say the same word
    // again after the "no".
    static SAID_AGAIN: Lazy<Regex> =
        Lazy::new(|| Regex::new(r"(?i),\s*(?:no|nahi)\b").expect("valid regex"));
    // "On the 1st. Or the 3rd actually" is a change of mind, not a choice.
    static OR_ACTUALLY: Lazy<Regex> =
        Lazy::new(|| Regex::new(r"(?i)[.?!]\s*or\b").expect("valid regex"));
    let bare = |w: &str| {
        w.trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase()
    };
    let again = |m: &regex::Match| {
        let before: Vec<String> = text[..m.start()]
            .split_whitespace()
            .rev()
            .take(5)
            .map(bare)
            .collect();
        text[m.end()..]
            .split_whitespace()
            .take(3)
            .map(bare)
            .any(|n| n.len() > 2 && before.contains(&n))
    };
    let actually = |m: &regex::Match| {
        text[m.end()..]
            .split_whitespace()
            .take(5)
            .any(|w| bare(w) == "actually")
    };
    let spans: Vec<(usize, usize)> = TAKEN_BACK
        .find_iter(text)
        .filter(|m| takes_back(text, m))
        .chain(SAID_AGAIN.find_iter(text).filter(again))
        .chain(OR_ACTUALLY.find_iter(text).filter(actually))
        .map(|m| {
            let mut from = 0;
            let mut ends = 0;
            for (i, c) in text[..m.start()].char_indices().rev() {
                if matches!(c, '?' | '\n') || (c == '.' && !text[..i].ends_with(char::is_numeric)) {
                    ends += 1;
                    if ends == 2 {
                        from = i;
                        break;
                    }
                }
            }
            // The cue's own last word can be the new value ("actually 6").
            let last = m
                .as_str()
                .rfind(char::is_whitespace)
                .map_or(m.start(), |i| m.start() + i + 1);
            let value = &text[last..m.end()];
            let is_value = value.starts_with(|c: char| c.is_ascii_digit())
                || value.to_lowercase().ends_with("day")
                || value.chars().count() == 1 && value != "I" && value != "i"
                || m.as_str().starts_with(|c: char| c.is_ascii_digit());
            let end = if is_value { last } else { m.end() };
            let rest = text[end..].to_lowercase();
            let not = m.as_str().to_lowercase().ends_with("not")
                || rest.trim_start_matches([',', ' ']).starts_with("not ");
            // "Kal milte hain, nahi kal nahi, parso".
            static NAHI_TWICE: Lazy<Regex> =
                Lazy::new(|| Regex::new(r"^\s*[\w']+(?:\s+ko)?\s+nahi\b").expect("valid regex"));
            let to = if let Some(twice) = NAHI_TWICE
                .find(&rest)
                .filter(|_| m.as_str().to_lowercase().ends_with("nahi"))
            {
                end + twice.end()
            } else if not {
                rest.trim_start_matches([',', ' '])
                    .find([',', '.', '?', '\n'])
                    .map_or(text.len(), |i| {
                        end + (rest.len() - rest.trim_start_matches([',', ' ']).len()) + i
                    })
            } else {
                end
            };
            (from, to)
        })
        .collect();

    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
        let inside = c.is_alphanumeric()
            || (matches!(c, '\'' | '\u{2019}') && start.is_some())
            || (matches!(c, '.' | ',' | ':')
                && start.is_some()
                && text[..i].ends_with(|p: char| p.is_ascii_digit())
                && text[i + 1..].starts_with(|n: char| n.is_ascii_digit()));
        match (inside, start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                let raw = text[s..i].trim_end_matches(['\'', '\u{2019}']);
                let before = text[..s].trim_end_matches([' ', '\t']);
                let mid = !before.is_empty()
                    && !before.ends_with(['.', '?', '!', '\n', ':', '-', '\u{2022}', '"'])
                    && !before.ends_with(char::is_numeric);
                let first = raw.chars().next().unwrap_or(' ');
                out.push(Word {
                    name: mid && first.is_uppercase() && !raw.starts_with("I'") && raw != "I",
                    lower: raw.replace('\u{2019}', "'").to_lowercase(),
                    taken_back: spans.iter().any(|(a, b)| s >= *a && s < *b),
                });
                start = None;
            }
            _ => {}
        }
    }
    out
}

/// The parts of a sentence, split where one thing ends and the next begins.
static PART: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)[,.;?!\n]+|\b(?:and|but|then|aur|lekin|par)\b").expect("valid regex")
});

fn sentences(text: &str) -> impl Iterator<Item = &str> {
    static END: Lazy<Regex> = Lazy::new(|| Regex::new(r"[.?!]\s+|\n+").expect("valid regex"));
    END.split(text).filter(|s| !s.trim().is_empty())
}

fn stem(w: &str) -> &str {
    let w = w.strip_suffix("'s").unwrap_or(w);
    for end in [
        "ings", "ing", "ies", "ied", "ed", "es", "ly", "er", "s", "e", "y",
    ] {
        if let Some(s) = w.strip_suffix(end) {
            if s.chars().count() >= 3 {
                return s;
            }
        }
    }
    w
}

/// The same word in another form, or a small spelling fix.
fn similar(a: &str, b: &str) -> bool {
    if a == b || same_family(a, b) {
        return true;
    }
    let (sa, sb) = (stem(a), stem(b));
    if sa == sb {
        return true;
    }
    let (la, lb) = (a.chars().count(), b.chars().count());
    let common = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
    if common >= 4 && common * 2 > la.max(lb) {
        return true;
    }
    let near = strsim::levenshtein(a, b);
    (la.min(lb) >= 4 && near <= 1) || (la.min(lb) >= 7 && near <= 2)
}

fn is_number(w: &str) -> bool {
    w.starts_with(|c: char| c.is_ascii_digit())
}

/// "1,200" and "1200" are the same number; "8.30" isn't "8:30" in every
/// locale, so only commas are ignored. "3rd" counts as 3.
fn number_key(w: &str) -> Option<String> {
    if let Some(i) = NUMBER_WORDS.iter().position(|n| *n == w) {
        return Some(i.to_string());
    }
    let digits = NUMBER.find(w)?;
    (digits.start() == 0).then(|| digits.as_str().replace(',', ""))
}

fn is_negative(w: &str) -> bool {
    NEGATIVE.contains(&w) || w.ends_with("n't")
}

/// "Except for one" and "I doubt it" say "not" without the word.
fn is_soft_negative(w: &str) -> bool {
    matches!(
        w,
        "except"
            | "doubt"
            | "avoid"
            | "hard"
            | "unlike"
            | "only"
            | "unclear"
            | "incomplete"
            | "incorrect"
            | "unsure"
            | "stop"
            | "stopped"
    )
}

fn meaningful(w: &str) -> bool {
    !STOP.contains(&w) && !is_number(w) && w.chars().count() > 1
}

fn has_phrase(joined: &str, phrase: &str) -> bool {
    joined.contains(&format!(" {phrase} "))
}

fn join(words: &[Word], keep: impl Fn(&Word) -> bool) -> String {
    let mut s = String::from(" ");
    for w in words.iter().filter(|w| keep(w)) {
        s.push_str(&w.lower);
        s.push(' ');
    }
    s
}

fn is_hinglish(words: &[Word]) -> bool {
    let hits = words
        .iter()
        .filter(|w| HINGLISH.contains(&w.lower.as_str()))
        .count();
    !words.is_empty() && hits * 4 >= words.len()
}

/// Whether the text is mostly Hinglish.
pub fn hinglish(text: &str) -> bool {
    is_hinglish(&scan(text))
}

/// Whether `output` still says what `input` said. The error names the reason
/// (for the log; never shown).
pub fn check(input: &str, output: &str, level: EditLevel) -> Result<(), String> {
    let lim = limits(level);
    let listed = LIST_MARK.is_match(output);
    let said = scan(&LIST_MARK.replace_all(input, " "));
    let wrote = scan(&LIST_MARK.replace_all(output, "\n"));
    if said.is_empty() || wrote.is_empty() {
        return Err("empty".into());
    }
    if wrote.len() > said.len() + 3 + said.len() / 10 {
        return Err("longer than what was said".into());
    }
    let taken_back = said.iter().any(|w| w.taken_back);

    check_numbers(&said, &wrote, listed)?;
    check_names(&said, &wrote)?;
    check_negation(&said, &wrote)?;
    // "Let's do it on Monday only." In Indian English that "only" just leans on
    // the word before it.
    let limits_said = LEANING_ONLY.replace_all(input, "$1");
    check_hedges(&scan(&limits_said), &said, &wrote)?;
    check_opposites(&said, &wrote)?;
    check_correction(&said, &wrote)?;
    check_when(&said, &wrote)?;
    check_who(&said, &wrote)?;
    check_spread(input, output)?;
    if !taken_back {
        check_breaks(input, output)?;
    }
    check_phrases(input, output)?;
    check_pairs(input, output)?;
    check_twice(input, output)?;
    // A correction puts words together that were said apart, and Hinglish
    // puts "subah tak" next to its verb.
    let in_order = if taken_back || is_hinglish(&said) {
        0.55
    } else {
        0.8
    };
    if level == EditLevel::Light && same_order(&said, &wrote) < in_order {
        return Err("words moved around".into());
    }

    // Language: Hinglish stays Hinglish, English stays English.
    let hinglish = is_hinglish(&said);
    // Only words you said: a shorter text, not another language.
    let same_words = wrote
        .iter()
        .all(|w| said.iter().any(|s| similar(&s.lower, &w.lower)));
    if hinglish != is_hinglish(&wrote) && said.len() >= 6 && !same_words {
        let hits = |ws: &[Word]| {
            ws.iter()
                .filter(|w| HINGLISH.contains(&w.lower.as_str()))
                .count() as f32
                / ws.len() as f32
        };
        if (hits(&said) - hits(&wrote)).abs() > 0.12 {
            return Err("language changed".into());
        }
    }

    // Nothing added.
    let known: HashSet<&str> = said.iter().map(|w| w.lower.as_str()).collect();
    let new: BTreeSet<&str> = wrote
        .iter()
        .map(|w| w.lower.as_str())
        .filter(|w| meaningful(w) && !known.contains(w))
        .filter(|w| !said.iter().any(|s| similar(&s.lower, w)))
        // "Open VC" -> "Open the Voicy app".
        .filter(|w| !(*w == "app" && wrote.iter().any(|o| o.lower == "voicy")))
        .collect();
    let allowed = if hinglish {
        1 + wrote.len() / 25
    } else {
        lim.new_base + wrote.len() / lim.new_per
    };
    if new.len() > allowed {
        return Err(format!("added words: {new:?}"));
    }

    // No sentence of its own, however short: "Let me know if you need more."
    for sentence in sentences(output) {
        let words = scan(sentence);
        let mine: Vec<&Word> = words.iter().filter(|w| meaningful(&w.lower)).collect();
        let known = mine
            .iter()
            .filter(|w| said.iter().any(|s| similar(&s.lower, &w.lower)))
            .count();
        if mine.len() >= 3 && known * 3 < mine.len() {
            return Err("added a sentence".into());
        }
    }
    // Nor a clause: "If we go back to the old way, we'll be fine."
    // High may put a whole clause in other words.
    let parts = (level != EditLevel::High).then(|| output.split([',', '.', '?', '!', ';', '\n']));
    for part in parts.into_iter().flatten() {
        let words = scan(part);
        let mine: Vec<&Word> = words
            .iter()
            .filter(|w| meaningful(&w.lower) && !w.lower.contains('\''))
            .collect();
        if words.len() >= 3
            && !mine.is_empty()
            && !mine
                .iter()
                .any(|w| said.iter().any(|s| similar(&s.lower, &w.lower)))
        {
            return Err(format!("added a clause with {:?}", mine[0].lower));
        }
    }
    // Nor one glued to the end of a line: "3. Offsite location Please let me
    // know if you have any questions."
    let mut run = 0;
    for w in wrote.iter().filter(|w| meaningful(&w.lower)) {
        let known = said.iter().any(|s| similar(&s.lower, &w.lower));
        run = if known { 0 } else { run + 1 };
        if run >= 4 {
            return Err(format!("added a phrase with {:?}", w.lower));
        }
    }
    // No sentence missing.
    let mut at = 0;
    for sentence in sentences(&LIST_MARK.replace_all(input, " ")) {
        let n = scan(sentence).len();
        let words = &said[at.min(said.len())..(at + n).min(said.len())];
        at += n;
        let mine: Vec<&Word> = words
            .iter()
            .filter(|w| meaningful(&w.lower) && !w.taken_back && !w.lower.contains("'"))
            .collect();
        let there = mine
            .iter()
            .filter(|w| wrote.iter().any(|o| similar(&w.lower, &o.lower)))
            .count();
        let gone = there == 0 || level == EditLevel::Light && there * 3 <= mine.len();
        let least = if level == EditLevel::Light { 2 } else { 3 };
        if words.len() >= 4 && mine.len() >= least && gone {
            return Err(format!("dropped the sentence with {:?}", mine[0].lower));
        }
    }

    // Light only cleans up, so no part of a sentence may go either:
    // "take a backup, tell the support team, then merge".
    if level == EditLevel::Light {
        let mut at = 0;
        for part in PART.split(input) {
            let n = scan(part).len();
            let words = &said[at.min(said.len())..(at + n).min(said.len())];
            at += n;
            let mine: Vec<&Word> = words
                .iter()
                .filter(|w| meaningful(&w.lower) && !w.taken_back)
                .collect();
            let there = mine
                .iter()
                .filter(|w| wrote.iter().any(|o| similar(&w.lower, &o.lower)))
                .count();
            // "Wait, what's our brand color" went with what it took back.
            let corrects = words.iter().any(|w| w.taken_back);
            if mine.len() >= 3 && there * 3 <= mine.len() && !corrects {
                return Err(format!("dropped the part with {:?}", mine[0].lower));
            }
        }
    }

    // Nothing dropped, except what was taken back or said twice.
    let mut seen = HashSet::new();
    let (mut total, mut kept, mut gap) = (0, 0, 0);
    for w in &said {
        if !meaningful(&w.lower) {
            continue;
        }
        let there = wrote.iter().any(|o| similar(&w.lower, &o.lower));
        if there {
            gap = 0;
        } else if !w.taken_back {
            gap += 1;
            if gap > lim.gap {
                return Err(format!("dropped a point near {:?}", w.lower));
            }
        }
        if !w.taken_back && seen.insert(w.lower.as_str()) {
            total += 1;
            kept += usize::from(there);
        }
    }
    // Short messages: one reworded word is a big share, so allow one miss.
    let slack = usize::from(total < 6) + 1;
    if ((kept + slack) as f32) < total as f32 * lim.kept {
        return Err(format!("kept only {kept} of {total} words"));
    }
    if taken_back && kept == 0 && total > 2 {
        return Err("nothing left".into());
    }
    Ok(())
}

fn check_numbers(said: &[Word], wrote: &[Word], listed: bool) -> Result<(), String> {
    let has = |ws: &[Word], k: &str| {
        ws.iter()
            .any(|w| number_key(&w.lower).as_deref() == Some(k))
    };
    for w in wrote {
        if let Some(k) = number_key(&w.lower) {
            // "one" is also a pronoun; a written "1" isn't.
            let ordinal = k
                .parse::<usize>()
                .ok()
                .filter(|_| w.lower.ends_with(|c: char| c.is_ascii_alphabetic()))
                .and_then(|n| ORDINALS.get(n.wrapping_sub(1)))
                .is_some_and(|o| said.iter().any(|s| s.lower == *o));
            if w.lower != "one" && !ordinal && !has(said, &k) {
                return Err(format!("new number {}", w.lower));
            }
        }
    }
    let all = join(wrote, |_| true);
    let any_left = wrote.iter().any(|w| number_key(&w.lower).is_some());
    for (i, w) in said.iter().enumerate() {
        let Some(k) = number_key(&w.lower) else {
            continue;
        };
        if has(wrote, &k) {
            continue;
        }
        let word = !is_number(&w.lower);
        let counts_a_list = said[i + 1..]
            .iter()
            .take(2)
            .any(|n| COUNTED.contains(&n.lower.as_str()));
        // "One, milk, two, eggs" counts items; "two cracks in the wall" is a
        // number of its own.
        let counts_items = listed
            && k.parse::<usize>().is_ok_and(|n| {
                said[..i]
                    .iter()
                    .any(|p| number_key(&p.lower) == Some((n - 1.min(n)).to_string()))
            });
        if w.lower == "one" || (word && (counts_items || counts_a_list)) {
            continue;
        }
        if w.lower == "two" && has_phrase(&all, "both") {
            continue;
        }
        if w.taken_back && (any_left || word) {
            continue;
        }
        // "Tiger 2024" -> "Tiger2024".
        if i > 0
            && wrote
                .iter()
                .any(|o| o.lower == format!("{}{}", said[i - 1].lower, w.lower))
        {
            continue;
        }
        return Err(format!("lost number {}", w.lower));
    }
    // "4.12.1 crashes, 4.12.0 works" isn't "4.12.0 crashes, 4.12.1 works".
    let order = |ws: &[Word], other: &[Word]| -> Vec<String> {
        let mut seen = Vec::new();
        for k in ws
            .iter()
            .filter(|w| !w.taken_back && is_number(&w.lower))
            .filter_map(|w| number_key(&w.lower))
        {
            if has(other, &k) && !seen.contains(&k) {
                seen.push(k);
            }
        }
        seen
    };
    if !said.iter().any(|w| w.taken_back) && order(said, wrote) != order(wrote, said) {
        return Err("numbers changed places".into());
    }
    Ok(())
}

const MONTHS: &[&str] = &[
    "january",
    "february",
    "march",
    "april",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

fn check_names(said: &[Word], wrote: &[Word]) -> Result<(), String> {
    // A name in the output must have been said, in some spelling.
    let heard = |n: &str| {
        said.iter()
            .any(|s| similar(&s.lower, n) || sounds_like(&s.lower, n))
    };
    for w in wrote.iter().filter(|w| w.name && meaningful(&w.lower)) {
        if !heard(&w.lower)
            && !said.windows(2).any(|p| {
                // "new york" / "NewYork", "face book" -> "Facebook"
                format!("{}{}", p[0].lower, p[1].lower) == w.lower
            })
        {
            return Err(format!("new name {}", w.lower));
        }
    }
    // "Ask Colin. No, Colin is travelling, ask Beatrice": Colin is out, and
    // the reason may go or move.
    let replaced = |n: &str| said.iter().any(|s| s.taken_back && s.lower == n);
    let order = |ws: &[Word], names: &[&str]| -> Vec<String> {
        let mut seen: Vec<String> = Vec::new();
        for w in ws.iter().filter(|w| !w.taken_back) {
            if let Some(n) = names.iter().find(|n| similar(n, &w.lower)) {
                if !seen.iter().any(|s| s == n) {
                    seen.push(n.to_string());
                }
            }
        }
        seen
    };
    let mut kept: Vec<&str> = Vec::new();
    for w in said.iter().filter(|w| w.name && meaningful(&w.lower)) {
        // "The. Camera": a pause makes the next word look like a name. It's
        // only a name if it's never written in lowercase.
        let there = wrote
            .iter()
            .any(|o| similar(&w.lower, &o.lower) || sounds_like(&w.lower, &o.lower));
        if there {
            if !w.taken_back && wrote.iter().any(|o| o.lower == w.lower) {
                kept.push(&w.lower);
            }
        } else if !w.taken_back && !replaced(&w.lower) {
            return Err(format!("lost name {}", w.lower));
        }
    }
    // "Anjali paid Mohit" isn't "Mohit paid Anjali".
    for w in wrote.iter().filter(|w| w.name && meaningful(&w.lower)) {
        if said.iter().any(|s| s.lower == w.lower && !s.taken_back) {
            kept.push(&w.lower);
        }
    }
    kept.retain(|n| {
        !n.trim_end_matches("'s").ends_with("day") && !MONTHS.contains(n) && !replaced(n)
    });
    kept.sort_unstable();
    kept.dedup();
    if kept.len() >= 2 && order(said, &kept) != order(wrote, &kept) {
        return Err("names changed places".into());
    }
    Ok(())
}

/// "VC" and "Voicey" are how the speech model hears "Voicy".
fn sounds_like(said: &str, wrote: &str) -> bool {
    wrote == "voicy" && matches!(said, "vc" | "voicey" | "voici" | "voicy's" | "voice")
}

/// Words that turn a sentence around when one replaces the other.
const OPPOSITES: &[(&[&str], &[&str])] = &[
    (
        &[
            "approved", "accepted", "approve", "accept", "approves", "accepts",
        ],
        &[
            "rejected", "declined", "reject", "decline", "rejects", "refused",
        ],
    ),
    (
        &[
            "increase",
            "increased",
            "up",
            "higher",
            "more",
            "raise",
            "raised",
            "rose",
            "grew",
        ],
        &[
            "decrease",
            "decreased",
            "lower",
            "less",
            "fewer",
            "reduce",
            "reduced",
            "dropped",
            "fell",
        ],
    ),
    (
        &["open", "opened", "opens"],
        &["closed", "close", "closes", "shut"],
    ),
    (&["win", "won"], &["lose", "lost"]),
    (&["buy", "bought"], &["sell", "sold"]),
    (
        &["start", "started", "starts", "begin"],
        &["stop", "stopped", "finish", "ended"],
    ),
    (&["cheaper", "cheap"], &["expensive", "costly"]),
    (&["always"], &["never", "rarely"]),
    (&["left"], &["right"]),
    (&["on"], &["off"]),
    (&["minutes", "minute"], &["hours", "hour", "seconds"]),
    (
        &["day", "daily", "days"],
        &[
            "week", "weekly", "month", "monthly", "year", "yearly", "weeks", "months", "years",
        ],
    ),
    (
        &["week", "weekly", "weeks"],
        &["month", "monthly", "year", "yearly", "months", "years"],
    ),
    (
        &["month", "monthly", "months"],
        &["year", "yearly", "years", "annually"],
    ),
];

/// Neither side of a pair may appear in the output when only the other one
/// was said.
fn check_opposites(said: &[Word], wrote: &[Word]) -> Result<(), String> {
    let has = |ws: &[Word], set: &[&str]| ws.iter().any(|w| set.contains(&w.lower.as_str()));
    for (a, b) in OPPOSITES {
        for (x, y) in [(a, b), (b, a)] {
            if has(wrote, x) && !has(said, x) && has(said, y) && !has(wrote, y) {
                return Err(format!("{:?} became {:?}", y[0], x[0]));
            }
        }
    }
    Ok(())
}

/// "Turn left, I mean right": the first value is the wrong one. It can't be
/// what's left when the one that replaced it is gone.
fn check_correction(said: &[Word], wrote: &[Word]) -> Result<(), String> {
    let counts = |w: &str| meaningful(w) || matches!(w, "left" | "right");
    let in_output = |w: &&Word| wrote.iter().any(|o| o.lower == w.lower);
    for i in 0..said.len().saturating_sub(1) {
        if !said[i].taken_back || said[i + 1].taken_back {
            continue;
        }
        let next = &said[i + 1..(i + 6).min(said.len())];
        let old: Vec<&Word> = said[..=i]
            .iter()
            .rev()
            .take_while(|w| w.taken_back)
            .filter(|w| counts(&w.lower))
            .filter(|w| !said.iter().any(|s| !s.taken_back && s.lower == w.lower))
            // In "the button should be blue, wait, teal" only "blue" is wrong.
            .enumerate()
            .filter(|(n, w)| {
                *n == 0
                    || w.name
                    || is_number(&w.lower)
                    || matches!(w.lower.as_str(), "left" | "right")
            })
            .map(|(_, w)| w)
            .collect();
        let new: Vec<&Word> = next
            .iter()
            .filter(|w| counts(&w.lower))
            .filter(|w| !said[..=i].iter().any(|s| s.lower == w.lower))
            // "The code is 4417. Wait, that's the old one. It's 7702."
            .chain(said[i + 1..].iter().take(12).filter(|w| {
                w.name || is_number(&w.lower) || matches!(w.lower.as_str(), "left" | "right")
            }))
            .collect();
        // "Teen plate, nahi char plate" isn't "teen plate, char plate".
        // ("Do" and "ek" are left out: "bana do" isn't a number.)
        const DAYS: &[&str] = &["aaj", "kal", "parso", "subah", "shaam", "dopahar", "raat"];
        const COUNTS: &[&str] = &[
            "teen", "char", "chaar", "paanch", "chhe", "saat", "aath", "nau", "das",
        ];
        let kind = |w: &Word| {
            let word = w.lower.as_str();
            if DAYS.contains(&word) || word.ends_with("day") {
                Some(0)
            } else if is_number(word) || COUNTS.contains(&word) {
                Some(1)
            } else if w.name {
                Some(2)
            } else {
                None
            }
        };
        let explained = wrote.iter().any(|w| {
            is_negative(&w.lower)
                || takes_back_word(&w.lower)
                || matches!(
                    w.lower.as_str(),
                    "instead" | "rather" | "than" | "as" | "because"
                )
        });
        let was = said[..=i]
            .iter()
            .rev()
            .take_while(|w| w.taken_back)
            .take(8)
            .find(|w| kind(w).is_some());
        let now = next.iter().find(|w| kind(w).is_some());
        if let (Some(was), Some(now)) = (was, now) {
            let again = said.iter().any(|s| !s.taken_back && s.lower == was.lower);
            if kind(was) == kind(now)
                && was.lower != now.lower
                && !again
                && in_output(&was)
                && in_output(&now)
                && !explained
            {
                return Err(format!("kept both {:?} and {:?}", was.lower, now.lower));
            }
        }
        if let Some(kept) = old.iter().find(|w| in_output(w)) {
            if !new.is_empty() && !new.iter().any(in_output) {
                return Err(format!("kept {:?}, which was taken back", kept.lower));
            }
        }
    }
    Ok(())
}

/// When things happen: the day it was, which floor, and "until".
fn check_when(said: &[Word], wrote: &[Word]) -> Result<(), String> {
    let has = join(wrote, |_| true);
    for (day, same) in [
        ("yesterday", &["yesterday", "last"][..]),
        ("tomorrow", &["tomorrow", "tomorrow's"][..]),
        ("tonight", &["tonight", "tonight's", "evening"][..]),
        ("parso", &["parso", "parson"][..]),
    ] {
        if said.iter().any(|w| w.lower == day && !w.taken_back)
            && !same.iter().any(|k| has_phrase(&has, k))
        {
            return Err(format!("lost {day:?}"));
        }
    }
    const PLACED: &[&str] = &[
        "floor", "street", "week", "quarter", "half", "grade", "class", "round", "place", "phase",
        "draft", "attempt", "chapter", "semester",
    ];
    for pair in said.windows(2) {
        if ORDINALS.contains(&pair[0].lower.as_str())
            && PLACED.contains(&pair[1].lower.as_str())
            && !pair[0].taken_back
            && !has_phrase(&has, &pair[0].lower)
            && !wrote.iter().any(|w| {
                w.lower.starts_with(|c: char| c.is_ascii_digit())
                    && w.lower.ends_with(|c: char| c.is_ascii_alphabetic())
            })
        {
            return Err(format!("lost {:?}", pair[0].lower));
        }
    }
    // "After the 10th" isn't "from the 10th".
    for (side, same) in [
        (
            "after",
            &[
                "after",
                "past",
                "beyond",
                "following",
                "since",
                "later",
                "if",
            ][..],
        ),
        (
            "before",
            &["before", "by", "until", "till", "prior", "earlier", "ahead"][..],
        ),
    ] {
        for i in (0..said.len()).filter(|i| said[*i].lower == side && !said[*i].taken_back) {
            // "After three months" may become "in three months".
            const LENGTHS: &[&str] = &["second", "minute", "hour", "day", "week", "month", "year"];
            if said[i + 1..]
                .iter()
                .take(4)
                .any(|w| LENGTHS.contains(&w.lower.trim_end_matches('s')))
            {
                continue;
            }
            // Only "after 6", "after the 10th": right in front of the number.
            let Some(number) = said[i + 1..]
                .iter()
                .take(2)
                .find_map(|w| number_key(&w.lower))
            else {
                continue;
            };
            let at = wrote
                .iter()
                .position(|w| number_key(&w.lower).as_deref() == Some(number.as_str()));
            if let Some(at) = at {
                let near = &wrote[at.saturating_sub(4)..(at + 4).min(wrote.len())];
                if !near.iter().any(|w| same.contains(&w.lower.as_str())) {
                    return Err(format!("lost {side:?} with {number:?}"));
                }
            }
        }
    }
    // "Don't stop until it's done" isn't "don't stop when it's done".
    let heard = join(said, |_| true);
    if (has_phrase(&heard, "until") || has_phrase(&heard, "till")) && !has_phrase(&heard, "when") {
        for (i, w) in wrote.iter().enumerate() {
            if is_negative(&w.lower) && wrote[i..].iter().take(6).any(|n| n.lower == "when") {
                return Err("\"until\" became \"when\"".into());
            }
        }
    }
    Ok(())
}

/// "We are not ready" isn't "I'm not ready".
fn check_who(said: &[Word], wrote: &[Word]) -> Result<(), String> {
    fn person(w: &str) -> Option<u8> {
        Some(match w.split('\'').next().unwrap_or(w) {
            "i" => 0,
            "we" => 1,
            "you" => 2,
            "he" => 3,
            "she" => 4,
            "they" => 5,
            _ => return None,
        })
    }
    // Who the word is about: the closest person before it.
    let about = |ws: &[Word], i: usize, reach: usize| {
        ws[i.saturating_sub(reach)..i]
            .iter()
            .rev()
            .find_map(|w| person(&w.lower))
    };
    for i in 0..wrote.len() {
        let word = &wrote[i].lower;
        if !meaningful(word) || person(word).is_some() {
            continue;
        }
        let Some(now) = about(wrote, i, 3) else {
            continue;
        };
        let was: Vec<Option<u8>> = (0..said.len())
            .filter(|j| said[*j].lower == *word)
            .map(|j| about(said, j, 4))
            .collect();
        // "I think we should" -> "I think it should": the thinking is mine.
        let mine = |w: &Word| {
            matches!(
                w.lower.as_str(),
                "think" | "feel" | "guess" | "believe" | "hope" | "told" | "said"
            )
        };
        if now == 0 && wrote[i.saturating_sub(3)..i].iter().any(mine) {
            continue;
        }
        // Only "I" and "we" trade places in practice; "he" for "the client"
        // and "you" for an instruction are fine.
        if now <= 1 && !was.is_empty() && was.iter().all(|w| *w == Some(1 - now)) {
            return Err(format!("someone else's {word:?}"));
        }
    }
    Ok(())
}

/// Each word with the mark that follows it, if any.
fn joints(text: &str) -> Vec<(String, Option<char>)> {
    let mut out: Vec<(String, Option<char>)> = Vec::new();
    for line in text.lines() {
        for token in line.split_whitespace() {
            let word = token
                .trim_matches(|c: char| !c.is_alphanumeric())
                .replace('\u{2019}', "'")
                .to_lowercase();
            if word.is_empty() {
                continue;
            }
            let mark = token.chars().last().filter(|c| !c.is_alphanumeric());
            out.push((word, mark));
        }
        if let Some(last) = out.last_mut() {
            last.1 = last.1.or(Some('\n'));
        }
    }
    out
}

/// A sentence break that moved gives a phrase to the wrong sentence: "that's
/// hard to do, I think. I've been trying" isn't "that's hard to do. I think
/// I've been trying".
fn check_breaks(input: &str, output: &str) -> Result<(), String> {
    let ends = |m: Option<char>| matches!(m, Some('.' | '?' | '!'));
    let (mut a, b) = (joints(input), joints(output));
    // "The price. I mean, people pay more" is two sentences without the
    // "I mean" too.
    let mut at = 1;
    while at + 1 < a.len() {
        let pair = (a[at].0.as_str(), a[at + 1].0.as_str());
        if ends(a[at - 1].1) && matches!(pair, ("i", "mean") | ("you", "know")) {
            a.drain(at..at + 2);
            if let (Some(word), Some(next)) = (a.get(at - 1), a.get(at)) {
                if b.windows(2)
                    .any(|p| p[0].0 == word.0 && p[0].1.is_none() && p[1].0 == next.0)
                {
                    return Err(format!("joined two sentences at {:?}", next.0));
                }
            }
        }
        at += 1;
    }
    // "Logo change karna baaki hai, woh" isn't "logo change karna. Baaki hai,
    // woh".
    if hinglish(input) {
        for k in (0..b.len().saturating_sub(1)).filter(|k| ends(b[*k].1)) {
            let short = b[k + 1..].iter().take(2).any(|w| w.1.is_some());
            let whole = a
                .windows(2)
                .any(|p| p[0].0 == b[k].0 && p[1].0 == b[k + 1].0 && p[0].1.is_none());
            if short && whole && b[k + 1..].len() > 2 {
                return Err(format!("cut a sentence after {:?}", b[k].0));
            }
        }
    }
    for i in 0..a.len().saturating_sub(1) {
        let (word, next) = (&a[i], &a[i + 1]);
        if word.1.is_none()
            || ends(word.1)
                && super::passages::cut_off(i.checked_sub(1).map_or("", |p| &a[p].0), &word.0)
        {
            continue;
        }
        let Some(j) = b
            .windows(2)
            .position(|p| p[0].0 == word.0 && p[0].1.is_none() && p[1].0 == next.0)
        else {
            continue;
        };
        // The break is gone here, and there's a new one close by.
        let moved = (j.saturating_sub(7)..(j + 9).min(b.len() - 1))
            .filter(|k| *k != j && ends(b[*k].1))
            .any(|k| {
                a.windows(2).any(|p| {
                    p[0].0 == b[k].0
                        && p[1].0 == b[k + 1].0
                        // At a comma only a short phrase changes sides; "it's
                        // low, it lasts two hours. If you ..." is a new sentence.
                        && (p[0].1.is_none()
                            || ends(word.1)
                                && p[0].1 == Some(',')
                                && k < j
                                && j - k <= 3
                                && !matches!(p[1].0.as_str(), "so" | "and" | "but" | "because"))
                })
            });
        if moved {
            return Err(format!("moved the break after {:?}", word.0));
        }
        // "I don't know. What would you do?" isn't "I don't know what would
        // you do?"
        let before = a[..i].iter().rev().take_while(|w| !ends(w.1)).count();
        let after = a[i + 1..].iter().take_while(|w| !ends(w.1)).count();
        if ends(word.1)
            && before >= 2
            && after >= 2
            && matches!(
                next.0.as_str(),
                "what"
                    | "why"
                    | "how"
                    | "where"
                    | "who"
                    | "nothing"
                    | "never"
                    | "nobody"
                    | "i"
                    | "i'd"
                    | "i'll"
                    | "i'm"
                    | "i've"
            )
        {
            return Err(format!("joined two sentences at {:?}", next.0));
        }
    }
    Ok(())
}

/// "Red for errors, yellow for warnings" isn't "yellow for errors, red for
/// warnings".
fn check_pairs(input: &str, output: &str) -> Result<(), String> {
    const LINKS: &[&str] = &["for", "to", "on", "at", "from", "gets", "is", "does"];
    let counts = |w: &str| meaningful(w) || matches!(w, "left" | "right");
    // Each thing after a link, with the words just before the link.
    let pairs = |ws: &[Word]| -> Vec<(String, HashSet<String>)> {
        (0..ws.len())
            .filter(|i| LINKS.contains(&ws[*i].lower.as_str()))
            .filter_map(|i| {
                let what = ws[i + 1..].iter().take(3).find(|w| counts(&w.lower))?;
                let near = ws[..i]
                    .iter()
                    .rev()
                    .take(4)
                    .take_while(|w| !LINKS.contains(&w.lower.as_str()))
                    .filter(|w| counts(&w.lower))
                    .map(|w| w.lower.clone())
                    .collect();
                Some((what.lower.clone(), near))
            })
            .collect()
    };
    let pairs = |text: &str| -> Vec<(String, HashSet<String>)> {
        let mut all: Vec<(String, HashSet<String>)> = Vec::new();
        for (what, near) in text
            .split([',', '.', '?', '!', ';', '\n'])
            .flat_map(|part| pairs(&scan(part)))
        {
            match all.iter_mut().find(|(w, _)| *w == what) {
                Some((_, words)) => words.extend(near),
                None => all.push((what, near)),
            }
        }
        all
    };
    let (a, b) = (pairs(input), pairs(output));
    for (x, x_said) in &a {
        for (y, y_said) in a.iter().filter(|(y, _)| y != x) {
            let near = |what: &str| b.iter().find(|(w, _)| w == what).map(|(_, n)| n);
            let (Some(x_now), Some(y_now)) = (near(x), near(y)) else {
                continue;
            };
            // A word that was only with `y` is now only with `x`.
            let crossed = y_said
                .difference(x_said)
                .find(|w| *w != x && *w != y && x_now.contains(*w) && !y_now.contains(*w));
            if let Some(word) = crossed {
                return Err(format!("{word:?} went from {y:?} to {x:?}"));
            }
        }
    }
    Ok(())
}

/// Small phrases that turn the meaning around when they go.
fn check_phrases(input: &str, output: &str) -> Result<(), String> {
    // "Explain it like I'm five" isn't "I'm five".
    static AS_IF: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)\blike\s+(?:i'm|i\s+am|i\s+was|you're|he's|she's|it's)\s+(?:an?\b|\d|two|three|four|five|six|seven|eight|nine|ten)").expect("valid regex")
    });
    static LIKE: Lazy<Regex> =
        Lazy::new(|| Regex::new(r"(?i)\b(?:like|as\s+if|as\s+though)\b").expect("valid regex"));
    static FEELS: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)\b(?:feels?|felt|looks?|seems?|sounds?)\s+like\b").expect("valid regex")
    });
    if AS_IF.is_match(&FEELS.replace_all(input, "")) && !LIKE.is_match(output) {
        return Err("lost \"like\"".into());
    }
    // "Me and Dhruv" isn't "Dhruv", nor "me will".
    static ME_AND: Lazy<Regex> =
        Lazy::new(|| Regex::new(r"\b[Mm]e and \p{Lu}").expect("valid regex"));
    static ME: Lazy<Regex> =
        Lazy::new(|| Regex::new(r"\b(?:[Mm]e|I|[Ww]e|[Mm]y|[Uu]s|[Oo]ur)\b").expect("valid regex"));
    static ME_WILL: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)\bme\s+(?:will|is|am|are|can|has|have|handles?)\b").expect("valid regex")
    });
    if ME_AND.is_match(input) && !ME.is_match(output)
        || ME_WILL.is_match(output) && !ME_WILL.is_match(input)
    {
        return Err("lost \"me\"".into());
    }
    let count = |text: &str, words: &[&str]| {
        joints(text)
            .iter()
            .filter(|w| words.contains(&w.0.as_str()))
            .count()
    };
    // "Appointment Friday ko hai, toh gaadi ready rakhna" says two things.
    if count(input, &["toh"]) > 0
        && count(output, &["toh", "isliye", "so"]) == 0
        && count(output, &["hai", "hain"]) < count(input, &["hai", "hain"])
        && joints(output).iter().filter(|w| w.1.is_some()).count() < 2
    {
        return Err("lost \"toh\"".into());
    }
    // "It works on Mac. Don't change the lock file" gives no reason.
    const REASONS: &[&str] = &[
        "so",
        "because",
        "since",
        "as",
        "then",
        "therefore",
        "toh",
        "isliye",
        "hence",
        "cause",
        "if",
        "reason",
        "why",
        "that's",
        "kyunki",
    ];
    // "So yeah" gives no reason either.
    static SO_YEAH: Lazy<Regex> =
        Lazy::new(|| Regex::new(r"(?i)\bso\s+yeah\b").expect("valid regex"));
    if count(output, &["so"]) > 0 && count(&SO_YEAH.replace_all(input, ""), REASONS) == 0 {
        return Err("added \"so\"".into());
    }
    // "Do they know, or should I ask?" gives a choice.
    static CHOICE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)\bor\s+(?:should|shall|do|does|did|can|could|is|are|will|would)\s+(?:i|we|you|he|she|they|it)\b[^.!]*\?").expect("valid regex")
    });
    if CHOICE.is_match(input) && count(output, &["or", "otherwise"]) == 0 {
        return Err("lost the choice".into());
    }
    // "A poem about the monsoon" needs the monsoon.
    static ABOUT: Lazy<Regex> = Lazy::new(|| {
        Regex::new(
            r"(?i)\babout\s+(?:the\s+|a\s+|an\s+|our\s+|my\s+|your\s+)?([\w']+)\s*(?:[,.?!]|$)",
        )
        .expect("valid regex")
    });
    let wrote = scan(output);
    let said = scan(input);
    for topic in ABOUT.captures_iter(input).map(|c| c[1].to_lowercase()) {
        if meaningful(&topic)
            && number_key(&topic).is_none()
            && !said.iter().any(|w| w.taken_back && w.lower == topic)
            && !wrote.iter().any(|w| similar(&w.lower, &topic))
        {
            return Err(format!("lost what it's about: {topic:?}"));
        }
    }
    // "Cancel, nahi toh 5 baje": here "nahi toh" means "otherwise".
    static OTHERWISE: Lazy<Regex> =
        Lazy::new(|| Regex::new(r"(?i)[,.]\s*(?:aur\s+|ya\s+)?nahi\s+toh\b").expect("valid regex"));
    if OTHERWISE.is_match(input)
        && !OTHERWISE.is_match(output)
        && count(output, &["warna", "varna", "otherwise"]) == 0
    {
        return Err("lost \"nahi toh\"".into());
    }
    // "Uncle Joe, no wait, he's out of town, give them to Rita": without
    // Joe, "he" is nobody.
    static WHO: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)\b(?:wait|no|sorry|actually)\s*,?\s*(he|she)(?:'s|\s+is)\b")
            .expect("valid regex")
    });
    if let Some(who) = WHO.captures(input) {
        let gone = said
            .iter()
            .rev()
            .find(|w| w.taken_back && w.name)
            .is_some_and(|n| !wrote.iter().any(|w| w.lower == n.lower));
        let who = who[1].to_lowercase();
        if gone
            && wrote
                .iter()
                .any(|w| w.lower.split('\'').next() == Some(who.as_str()))
        {
            return Err(format!("{who:?} is nobody"));
        }
    }
    // "Five hours, because of the construction" isn't "including".
    const CAUSES: &[&str] = &[
        "because", "due", "as", "since", "owing", "so", "given", "with", "for", "thanks", "from",
        "caused", "causes",
    ];
    if input.to_lowercase().contains("because of") && count(output, CAUSES) == 0 {
        return Err("lost \"because of\"".into());
    }
    // Polite endings nobody said.
    let (heard, text) = (input.to_lowercase(), output.to_lowercase());
    for phrase in [
        "let me know",
        "feel free",
        "look forward",
        "looking forward",
        "hesitate",
        "hope this",
        "any questions",
    ] {
        let own = phrase.split(' ').next_back().unwrap_or(phrase);
        if text.contains(phrase) && !heard.contains(own) && !heard.contains("tell me") {
            return Err(format!("added {phrase:?}"));
        }
    }
    if heard.contains("i mean it") && text.contains("i mean, it") {
        return Err("cut \"I mean it\"".into());
    }
    // "Two things: ..." has two.
    static HOW_MANY: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)^\W*(?:\w+\s+){0,4}?(two|three|four|five|do|teen|chaar|char|paanch)\s+(?:\w+\s+)?(?:things|points|reasons|options|problems|issues|updates|questions|cheezein|baatein|kaam)\b").expect("valid regex")
    });
    if let Some(many) = HOW_MANY.captures(input) {
        let many = match many[1].to_lowercase().as_str() {
            "two" | "do" => 2,
            "three" | "teen" => 3,
            "four" | "chaar" | "char" => 4,
            _ => 5,
        };
        let items = LIST_MARK.find_iter(output).count();
        if items == many + 1 && LIST_MARK.find(output).is_some_and(|m| m.start() == 0) {
            return Err("counted the heading as an item".into());
        }
    }
    // "They fixed it, but still." stands on its own.
    static STILL: Lazy<Regex> =
        Lazy::new(|| Regex::new(r"(?i)\bbut\s+still\s*\.").expect("valid regex"));
    if STILL.is_match(input) && count(output, &["still", "though", "although", "anyway"]) == 0 {
        return Err("lost \"but still\"".into());
    }
    // "Actually no, keep it, delete the third one" does both.
    const ORDERS: &[&[&str]] = &[
        &["delete", "remove", "cut", "drop"],
        &["cancel"],
        &["sell"],
        &["close"],
        &["open"],
    ];
    if said.iter().any(|w| w.taken_back) {
        for order in ORDERS {
            let has = |ws: &[Word], asked: bool| {
                (0..ws.len()).any(|i| {
                    order.contains(&ws[i].lower.as_str())
                        // "Don't delete it, hide it" needs no "delete".
                        && !(asked
                            && (ws[i].taken_back
                                || ws[i.saturating_sub(2)..i]
                                    .iter()
                                    .any(|w| is_negative(&w.lower))))
                })
            };
            if has(&said, true) && !has(&wrote, false) {
                return Err(format!("lost {:?}", order[0]));
            }
        }
    }
    // "If it doesn't count, it doesn't count."
    let clauses = |text: &str| -> Vec<String> {
        text.split([',', '.', '?', '!', ';', '\n'])
            .map(|c| {
                scan(c)
                    .iter()
                    .map(|w| w.lower.as_str())
                    .filter(|w| !matches!(*w, "if" | "and" | "but" | "or" | "so" | "then"))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .filter(|c| c.split(' ').count() >= 3)
            .collect()
    };
    let (before, after) = (clauses(input), clauses(output));
    for clause in &after {
        let times = |v: &[String]| v.iter().filter(|c| *c == clause).count();
        if times(&after) > times(&before).max(1) {
            return Err(format!("says {clause:?} twice"));
        }
    }
    // "Is this correct? She don't like coffee." asks something.
    static ASKS: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)(?:^|[.?!]\s+)(?:is|are|was|were|does|did|what|what's|why|how|when|where|who|which)\b[^.?!]{8,}\?").expect("valid regex")
    });
    static WHETHER: Lazy<Regex> =
        Lazy::new(|| Regex::new(r"(?i)\b(?:if|whether)\b").expect("valid regex"));
    if ASKS.is_match(input) && !output.contains('?') && !WHETHER.is_match(output) {
        return Err("lost the question".into());
    }
    Ok(())
}

/// "Don't change the name, and add a test" isn't "without changing the name
/// or adding a test".
fn check_spread(input: &str, output: &str) -> Result<(), String> {
    let parts: Vec<Vec<Word>> = PART.split(input).map(scan).collect();
    for sentence in sentences(output) {
        let words = scan(sentence);
        for i in (0..words.len()).filter(|i| is_negative(&words[*i].lower)) {
            let Some(or) = words[i..].iter().take(9).position(|w| w.lower == "or") else {
                continue;
            };
            let Some(next) = words[i + or..].iter().find(|w| meaningful(&w.lower)) else {
                continue;
            };
            let mut there = parts
                .iter()
                .filter(|p| p.iter().any(|w| similar(&w.lower, &next.lower)))
                .peekable();
            if there.peek().is_some()
                && there.all(|p| {
                    !p.iter()
                        .any(|w| is_negative(&w.lower) || matches!(w.lower.as_str(), "or" | "any"))
                })
                && !input.to_lowercase().contains(" or ")
            {
                return Err(format!("\"not\" spread to {:?}", next.lower));
            }
        }
    }
    Ok(())
}

/// A sentence that was said once must not be written twice.
fn check_twice(input: &str, output: &str) -> Result<(), String> {
    let plain = |text: &str| join(&scan(text), |_| true);
    let (said, wrote) = (plain(input), plain(output));
    for sentence in sentences(output) {
        let s = plain(sentence);
        if s.split_whitespace().count() >= 3
            && wrote.matches(s.trim_end()).count() > said.matches(s.trim_end()).count().max(1)
        {
            return Err("says something twice".into());
        }
    }
    Ok(())
}

/// Share of the kept words that come in the order they were said (longest
/// common subsequence). A light edit doesn't move things around.
fn same_order(said: &[Word], wrote: &[Word]) -> f32 {
    let a: Vec<&str> = said
        .iter()
        .filter(|w| meaningful(&w.lower))
        .map(|w| w.lower.as_str())
        .collect();
    let b: Vec<&str> = wrote
        .iter()
        .filter(|w| meaningful(&w.lower) && a.iter().any(|x| similar(x, &w.lower)))
        .map(|w| w.lower.as_str())
        .collect();
    if b.len() < 4 {
        return 1.0;
    }
    let mut row = vec![0usize; b.len() + 1];
    for x in &a {
        let mut diagonal = 0;
        for (j, y) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = if similar(x, y) {
                diagonal + 1
            } else {
                above.max(row[j])
            };
            diagonal = above;
        }
    }
    row[b.len()] as f32 / b.len() as f32
}

fn check_negation(said: &[Word], wrote: &[Word]) -> Result<(), String> {
    let count = |ws: &[Word], f: &dyn Fn(&Word) -> bool| {
        ws.iter()
            .enumerate()
            // "Don't forget the keys" only means "the keys".
            .filter(|(i, w)| {
                is_negative(&w.lower)
                    && f(w)
                    // "No no, don't": said three times, meant once.
                    && ws
                        .get(i + 1)
                        .is_none_or(|n| n.lower != "forget" && !is_negative(&n.lower))
            })
            .count()
    };
    // "Delete it. No, don't delete it, move it" needs no "not" once the
    // deleting itself is gone.
    let settled = |i: usize| {
        said[i + 1..]
            .iter()
            .find(|w| meaningful(&w.lower))
            .is_some_and(|w| {
                said[..i].iter().any(|s| s.lower == w.lower)
                    && !wrote.iter().any(|o| similar(&o.lower, &w.lower))
            })
    };
    // "No no, I already ate": an answer, which the edit may leave out.
    let answer = |i: usize| said[..=i].iter().all(|w| w.lower == "no");
    // "Run it until 90, and don't stop until then" says it twice.
    let twice = |i: usize| {
        let until = |ws: &[Word]| ws.iter().any(|w| w.lower == "until");
        said[i + 1..].first().is_some_and(|w| w.lower == "stop")
            && until(&said[..i])
            && until(wrote)
    };
    let settled = (0..said.len())
        .filter(|i| {
            is_negative(&said[*i].lower)
                && !said[*i].taken_back
                && (settled(*i) || answer(*i) || twice(*i))
        })
        .count();
    let must = count(said, &|w| !w.taken_back).saturating_sub(settled);
    let most = count(said, &|_| true);
    let now = count(wrote, &|_| true);
    // "Hide it instead of deleting it", "if not" -> "otherwise", and "I'm not
    // sure, somewhere around that" -> "around 200".
    let pair = |ws: &[Word], a: &[&str], b: &str| {
        ws.windows(2)
            .any(|p| a.contains(&p[0].lower.as_str()) && p[1].lower == b)
    };
    let soft = wrote.iter().any(|w| is_soft_negative(&w.lower))
        || pair(wrote, &["instead"], "of")
        || pair(wrote, &["rather"], "than")
        || pair(said, &["if"], "not") && wrote.iter().any(|w| w.lower == "otherwise")
        || must == 1
            && pair(said, &["not"], "sure")
            && wrote
                .iter()
                .any(|w| matches!(w.lower.as_str(), "around" | "about" | "roughly"));
    if (must > 0 && now == 0 && !soft)
        || (most == 0 && now > 0)
        || now + 1 < must.min(4)
        || now > most + 1
    {
        return Err(format!("negation {must}..{most} became {now}"));
    }
    // "Kisi ne notice nahi kiya": the word before "nahi" says what didn't
    // happen.
    for i in (1..said.len()).filter(|i| said[*i].lower == "nahi" && !said[*i].taken_back) {
        let word = &said[i - 1];
        if meaningful(&word.lower)
            && !word.taken_back
            && wrote.iter().any(|w| is_negative(&w.lower))
            && !wrote.iter().any(|w| similar(&w.lower, &word.lower))
        {
            return Err(format!("lost {:?} before \"nahi\"", word.lower));
        }
    }
    // "We are not cancelling it, only pausing it" can't become "We are
    // cancelling it, only pausing it".
    // ("No" is mostly an answer or a correction: "yeah no, I agree".)
    for i in (0..said.len()).filter(|i| is_negative(&said[*i].lower) && said[*i].lower != "no") {
        let Some(word) = said[i + 1..].iter().take(2).find(|w| meaningful(&w.lower)) else {
            continue;
        };
        let times = |ws: &[Word]| ws.iter().filter(|w| similar(&w.lower, &word.lower)).count();
        // "Parso, nahi nahi, kal bhej dena": the "nahi" is about "parso".
        if said[i].taken_back && !word.taken_back {
            continue;
        }
        if times(said) != 1 || said.get(i + 1).is_some_and(|w| w.lower == "only") {
            continue;
        }
        if let Some(at) = wrote.iter().position(|w| similar(&w.lower, &word.lower)) {
            let near = &wrote[at.saturating_sub(7)..(at + 4).min(wrote.len())];
            let kept = near.iter().any(|w| {
                is_negative(&w.lower)
                    || is_soft_negative(&w.lower) && w.lower != "only"
                    || matches!(w.lower.as_str(), "instead" | "rather" | "until" | "unless")
            });
            if !kept {
                return Err(format!("lost \"not\" before {:?}", word.lower));
            }
        }
    }
    // What is negated must have been negated: "he isn't, she is" can't turn
    // into "he is, she isn't".
    let after = |ws: &[Word], i: usize, n: usize| -> Vec<String> {
        ws[i + 1..]
            .iter()
            .filter(|w| meaningful(&w.lower))
            .take(n)
            .map(|w| w.lower.clone())
            .collect()
    };
    let negated: Vec<String> = (0..said.len())
        .filter(|i| is_negative(&said[*i].lower))
        .flat_map(|i| {
            let mut v = after(said, i, 4);
            v.extend(said[..i].iter().rev().take(5).map(|w| w.lower.clone()));
            v
        })
        .collect();
    for i in (0..wrote.len()).filter(|i| is_negative(&wrote[*i].lower)) {
        let next = after(wrote, i, 2);
        if next.len() == 2 && !next.iter().any(|n| negated.iter().any(|s| similar(s, n))) {
            // Reworded ("isn't correct" -> "is wrong") is fine as long as the
            // word is new; a word you said without "not" isn't.
            if next
                .iter()
                .all(|n| said.iter().any(|s| similar(&s.lower, n)))
            {
                return Err(format!("negates {:?}", next[0]));
            }
        }
    }
    Ok(())
}

fn check_hedges(limits: &[Word], said: &[Word], wrote: &[Word]) -> Result<(), String> {
    let had = join(limits, |w| !w.taken_back);
    let all = join(said, |_| true);
    let has = join(wrote, |_| true);
    let had = had
        .replace(" as if ", " as ")
        .replace(" what if ", " what ")
        .replace(" then only ", " then ")
        .replace(" only got ", " got ");
    for (words, kept_as) in HEDGES {
        if let Some(h) = words.iter().find(|h| has_phrase(&had, h)) {
            if !kept_as.iter().any(|k| has_phrase(&has, k)) {
                return Err(format!("lost {h:?}"));
            }
        }
    }
    // Doubt or a limit nobody voiced.
    for (new, from) in [
        (
            "probably",
            &[
                "probably", "think", "guess", "likely", "should", "maybe", "might", "sure",
            ][..],
        ),
        (
            "maybe",
            &[
                "maybe", "might", "think", "could", "perhaps", "or", "may", "sure", "know",
                "possibly",
            ][..],
        ),
        (
            "might",
            &[
                "maybe", "might", "think", "could", "perhaps", "may", "possibly", "sure",
            ][..],
        ),
        (
            "only",
            &[
                "only", "just", "except", "nothing", "nobody", "sirf", "unless", "like", "but",
                "no", "not",
            ][..],
        ),
    ] {
        if has_phrase(&has, new) && !from.iter().any(|f| has_phrase(&all, f)) {
            return Err(format!("added {new:?}"));
        }
    }
    // "before 5" isn't "after 5".
    for (side, same) in [
        (
            "before",
            &[
                "before",
                "beforehand",
                "by",
                "until",
                "till",
                "earlier",
                "ahead",
                "prior",
                "pehle",
            ][..],
        ),
        (
            "after",
            &[
                "after",
                "once",
                "from",
                "later",
                "since",
                "then",
                "past",
                "when",
                "following",
                "afterwards",
                "in",
            ][..],
        ),
    ] {
        if has_phrase(&had, side)
            && !same.iter().any(|k| has_phrase(&has, k))
            && !LIST_WORDS.is_match(&had)
        {
            return Err(format!("lost {side:?}"));
        }
    }
    Ok(())
}

static LIST_WORDS: Lazy<Regex> =
    Lazy::new(|| Regex::new(r" after that | before that | then ").expect("valid regex"));

#[cfg(test)]
mod tests {
    use super::*;
    use EditLevel::{High, Light, Medium};

    fn ok(level: EditLevel, a: &str, b: &str) {
        assert_eq!(check(a, b, level), Ok(()), "{a:?} -> {b:?}");
    }
    fn bad(level: EditLevel, a: &str, b: &str) {
        assert!(check(a, b, level).is_err(), "should fail: {a:?} -> {b:?}");
    }

    #[test]
    fn grammar_and_layout_pass_at_light() {
        ok(
            Light,
            "i dont know if its going to work",
            "I don't know if it's going to work.",
        );
        ok(
            Light,
            "he dont like coffee but he like tea",
            "He doesn't like coffee, but he likes tea.",
        );
        ok(
            Light,
            "me and him goes to the office yesterday and we was late",
            "He and I went to the office yesterday, and we were late.",
        );
        ok(
            Light,
            "the agenda first budget review second hiring plan and finally the launch date",
            "The agenda:\n1. Budget review\n2. Hiring plan\n3. The launch date",
        );
        ok(
            Light,
            "groceries ke liye pehla doodh dusra bread aur teesra anda",
            "Groceries ke liye:\n1. Doodh\n2. Bread\n3. Anda",
        );
    }

    #[test]
    fn corrected_values_may_go() {
        ok(Light, "let's meet at 5 actually 6", "Let's meet at 6.");
        ok(
            Light,
            "We need 50 copies, uh no, make it 75 copies of the brochure by Friday.",
            "We need 75 copies of the brochure by Friday.",
        );
        ok(
            Light,
            "The invoice number is 4521, sorry 4512, and it was raised on March 3rd.",
            "The invoice number is 4512, and it was raised on March 3rd.",
        );
        ok(
            Light,
            "Can you ask Vikram, no not Vikram, Varun, can you ask Varun to share the login details?",
            "Can you ask Varun to share the login details?",
        );
    }

    #[test]
    fn rewriting_depends_on_the_level() {
        let said = "The thing is that we've been waiting for the design files for almost a week now, and without them we can't really start the development.";
        let high = "We've been waiting almost a week for the design files and can't start development without them.";
        ok(High, said, high);
        ok(Medium, said, high);
        bad(
            Light,
            "I just wanted to check whether the contract was reviewed by the lawyer in London",
            "Is the contract reviewed?",
        );
    }

    #[test]
    fn the_value_taken_back_never_wins() {
        let said = "Turn left at the signal, I mean right at the signal, and go straight.";
        bad(High, said, "Turn left at the signal and go straight.");
        ok(High, said, "Turn right at the signal and go straight.");
        let said = "She works there as a nurse, no, as a pharmacist.";
        bad(High, said, "She works there as a nurse.");
        ok(High, said, "She works there as a pharmacist.");
    }

    #[test]
    fn a_lost_not_fails_even_next_to_only() {
        let said = "We are not cancelling the project, we are only pausing it until April.";
        bad(
            High,
            said,
            "We're cancelling the project, only pausing it until April.",
        );
        ok(
            High,
            said,
            "We're only pausing the project until April, not cancelling it.",
        );
    }

    #[test]
    fn who_and_what_stay_apart() {
        let said = "I was thinking about the launch, and I feel like we are not really ready.";
        bad(High, said, "I'm not ready for the launch.");
        ok(High, said, "I feel like we're not ready for the launch.");
        let said = "Fix it but don't change the function signature, and add a test for it.";
        bad(
            High,
            said,
            "Fix it without changing the function signature or adding a test.",
        );
        ok(
            High,
            said,
            "Fix it without changing the function signature, and add a test.",
        );
        let said = "I have six years of experience, mostly in fintech, and I like design.";
        bad(
            High,
            said,
            "I have six years of experience in fintech and like design.",
        );
    }

    #[test]
    fn corrections_are_accepted() {
        for (said, edited) in [
            ("Take exit 3, no exit 7, exit 7 is closer.", "Take exit 7, exit 7 is closer."),
            ("She left in March 2019. Or 2020? Let me see, no it was 2019.", "She left in March 2019."),
            ("Aaj, nahi nahi, kal bhej dena files.", "Kal bhej dena files."),
            ("I want the door to be green, wait what did we say, it's grey right, so make it grey.", "I want the door to be grey, so make it grey."),
            ("Ask Peter to sign it. Hmm, no, Peter is away, ask Olga instead.", "Ask Olga to sign it, as Peter is away."),
            ("Hang the lamp on the left wall. No wait, the door is there. Hang it on the right one.", "Hang the lamp on the right wall."),
            ("Remove me from all lists. Actually not all, keep the weekly one.", "Remove me from all lists, keep the weekly one."),
        ] {
            ok(High, said, edited);
        }
    }

    #[test]
    fn numbers_and_breaks_stay_in_place() {
        bad(
            Light,
            "The build that fails is 3.2.1, build 3.2.0 works fine.",
            "The build that fails is 3.2.0. Build 3.2.1 works fine.",
        );
        bad(
            Light,
            "That's hard to do, I think. I've been trying for years.",
            "That's hard to do. I think I've been trying for years.",
        );
        bad(
            Medium,
            "I don't know. What would you do?",
            "I don't know what would you do?",
        );
        bad(
            High,
            "Explain why the sea is salty but like I'm five years old.",
            "Explain why the sea is salty, but I'm five years old.",
        );
        bad(
            High,
            "Is this sentence correct? He don't eat fish.",
            "He doesn't eat fish.",
        );
        bad(
            Medium,
            "Sara does the sound. Me and Omar do the food.",
            "Sara does the sound. Omar does the food.",
        );
        ok(
            Light,
            "I need a. New photo with a white. Background.",
            "I need a new photo with a white background.",
        );
    }

    #[test]
    fn clauses_keep_their_place() {
        bad(
            Medium,
            "Usko mat batana office mein, last time bahut hasa tha.",
            "Usko mat batana. Office mein last time bahut hasa tha.",
        );
        bad(
            High,
            "Dentist ka appointment Monday ko hai, 10:15 pe, toh car ready rakhna.",
            "Dentist ka appointment Monday ko 10:15 pe car ready rakhna.",
        );
        bad(
            High,
            "It works on Linux. Don't change the config unless you have to.",
            "It works on Linux, so don't change the config unless you have to.",
        );
        ok(
            Light,
            "Aaj, nahi nahi, kal hi bhej dena documents.",
            "Kal hi bhej dena documents.",
        );
    }

    #[test]
    fn choices_pairs_and_topics_stay() {
        for (level, said, wrong) in [
            (Medium, "Do they know when the bus leaves or should I ask them?", "Should I ask them?"),
            (Medium, "Use the big pan for rice, and the big, no the small one for eggs.", "Use the small pan for rice and the big one for eggs."),
            (Medium, "Close the first window. Actually no, keep it, close the second one.", "Keep the second window."),
            (Medium, "Everyone must pay before the 5th, or it doesn't count.", "Everyone must pay before the 5th. If it doesn't count, it doesn't count."),
            (High, "Write a short song about the harvest, um, six lines, and it should rhyme.", "Write a short song of about six lines that rhyme."),
            (Medium, "They fixed it, but still. I'd go again, just not on a Monday.", "They fixed it, but I'd go again, just not on a Monday."),
            (Medium, "Boss ko bolo ki file ready hai, bas naam change karna baaki hai, woh kal tak ho jayega.", "Boss ko bolo ki file ready hai, bas naam change karna. Baaki hai, woh kal tak ho jayega."),
        ] {
            bad(level, said, wrong);
        }
        for (said, edited) in [
            (
                "Use the big pan for rice, and the big, no the small one for eggs.",
                "Use the big pan for rice and the small one for eggs.",
            ),
            (
                "Aaj chalte hain, nahi aaj nahi, kal chalte hain, aaj garmi hai.",
                "Kal chalte hain, aaj garmi hai.",
            ),
            (
                "Do chai bana do, nahi teen chai, Karan bhi yahin hai.",
                "Teen chai bana do, Karan bhi yahin hai.",
            ),
            (
                "I'll come on the 7th. Or the 9th actually, because the 8th is a holiday.",
                "I'll come on the 9th, because the 8th is a holiday.",
            ),
        ] {
            ok(Medium, said, edited);
        }
    }

    #[test]
    fn slips_of_the_second_retraining() {
        for (level, said, wrong) in [
            (Light, "Teen kursi laga do, nahi char kursi, Mohan bhi aa raha hai.", "Teen kursi laga do, char kursi, Mohan bhi aa raha hai."),
            (Light, "Aaj, nahi nahi, kal hi bhej dena files.", "Aaj, kal hi bhej dena files."),
            (Light, "I don't think the problem is the size. I mean people buy the bigger one.", "I don't think the problem is the size people buy the bigger one."),
            (High, "It takes six hours by train because of the repairs.", "It takes six hours by train, including repairs."),
            (High, "Please check the meter. My number is 40021.", "Please check the meter, and let me know if there is any issue. My number is 40021."),
            (High, "Do cheezein yaad rakhna, ek toh gas band karna, aur doosra taala lagana.", "1. Cheezein yaad rakhna\n2. Gas band karna\n3. Taala lagana"),
        ] {
            bad(level, said, wrong);
        }
        ok(
            High,
            "Meet me at 5:30. Hmm, 5:30 is too late, make it 5.",
            "Meet me at 5, as 5:30 is too late.",
        );
    }

    #[test]
    fn slips_of_the_last_test() {
        bad(
            Medium,
            "Agar light gayi toh class cancel, nahi toh 4 baje online milte hain.",
            "Agar light gayi toh class cancel nahi, toh 4 baje online milte hain.",
        );
        bad(
            Light,
            "Give the file to Mr. Shah, no wait, he's on leave, give it to Ms. Rao.",
            "Give the file to Ms. Rao. He's on leave.",
        );
        ok(
            High,
            "Give the file to Mr. Shah, no wait, he's on leave, give it to Ms. Rao.",
            "Give the file to Ms. Rao, as Mr. Shah is on leave.",
        );
        bad(
            Medium,
            "Take the old one. You don't need speed, so yeah. And buy the case, not the strap.",
            "Take the old one. You don't need speed, so buy the case, not the strap.",
        );
        ok(
            Light,
            "I guess the. Printer is stuck again can you. Check it?",
            "I guess the printer is stuck again. Can you check it?",
        );
        ok(
            Medium,
            "Use Friday's list for this, no actually use Saturday's, Friday's had a typo.",
            "Use Saturday's list for this. Friday's had a typo.",
        );
        ok(
            Medium,
            "We need eggs, bread, no we have bread, eggs and jam.",
            "We need eggs and jam.",
        );
    }

    #[test]
    fn no_clause_of_its_own() {
        bad(
            Medium,
            "We can try it for a month and see. If the errors go up we go back to the old way.",
            "We can try it for a month and see if the errors go up. If we go back to the old way, we'll be fine.",
        );
    }

    #[test]
    fn small_facts_stay() {
        bad(
            High,
            "There's good sunlight, but it's on the fifth floor and there's no lift. Let me see two more places.",
            "There's good sunlight but no lift. Let me see two more places.",
        );
        bad(
            High,
            "Site visit. Two cracks in the wall, one near the window, one near the roof. Plumbing is done.",
            "Site visit:\n- Cracks in the wall, one near the window and one near the roof\n- Plumbing done",
        );
        ok(
            Light,
            "One, buy milk, two, call the bank, three, book a cab.",
            "1. Buy milk\n2. Call the bank\n3. Book a cab",
        );
        bad(
            Medium,
            "Server down ho gaya tha raat ko, aur kisi ne notice nahi kiya.",
            "Raat ko server down ho gaya tha, aur kisi ne nahi kiya.",
        );
    }

    #[test]
    fn plans_stay_plans() {
        let said = "I was going to call you yesterday, but I got busy with the kids.";
        bad(
            High,
            said,
            "I called you yesterday, but got busy with the kids.",
        );
        ok(
            High,
            said,
            "I meant to call you yesterday but got busy with the kids.",
        );
    }

    #[test]
    fn after_stays_after() {
        let said = "The rent is due on the 5th, and there's a 2 percent late fee after the 10th.";
        bad(
            High,
            said,
            "The rent is due on the 5th, with a 2 percent late fee from the 10th.",
        );
        ok(
            High,
            said,
            "The rent is due on the 5th, with a 2 percent late fee after the 10th.",
        );
        ok(
            Light,
            "Open VC and hold the key.",
            "Open the Voicy app and hold the key.",
        );
    }

    #[test]
    fn nothing_is_lost_or_doubled() {
        bad(
            Light,
            "I missed one edge case. They said they'll get back by next week. Fingers crossed.",
            "I missed one edge case. Fingers crossed.",
        );
        bad(
            High,
            "The agenda is first the Q3 numbers, second hiring, and third the offsite location.",
            "The agenda:\n1. Q3 numbers\n2. Hiring\n3. Offsite location Please let me know if you have any further questions regarding this matter.",
        );
        bad(
            Light,
            "Check that the tests pass, take a backup, tell the support team, and then merge it.",
            "Check that the tests pass, take a backup, and then merge it.",
        );
        bad(
            High,
            "Firstly the onboarding is too long. And lastly, the dark mode is great, please keep it.",
            "1. The onboarding is too long\n2. The dark mode is great, please keep it\n\nPlease keep it.",
        );
    }

    #[test]
    fn when_and_where_stay() {
        let said = "Run it until the score is above 90 and don't stop until we are there.";
        bad(
            High,
            said,
            "Run it until the score is above 90 and don't stop when we are there.",
        );
        ok(High, said, "Run it until the score is above 90.");
        let said = "He was quiet all week, and yesterday he missed the standup.";
        bad(High, said, "He was quiet all week and missed the standup.");
        ok(
            High,
            said,
            "He was quiet all week and missed the standup yesterday.",
        );
        let said = "The rooms are big, but it's on the fifth floor and there's no lift.";
        bad(High, said, "The rooms are big, but there's no lift.");
        ok(
            High,
            said,
            "The rooms are big, but it's on the 5th floor with no lift.",
        );
    }

    #[test]
    fn changed_facts_fail_at_every_level() {
        for level in [Light, Medium, High] {
            bad(
                level,
                "the rent is 32,000 and it is on the fifth floor",
                "The rent is 23,000, and it's on the fifth floor.",
            );
            bad(level, "it is not ready", "It is ready.");
            bad(level, "i can come tomorrow", "I can't come tomorrow.");
            bad(
                level,
                "He probably won't join, but he didn't say no.",
                "He won't join, but he didn't say no.",
            );
            bad(
                level,
                "Only Sneha and I have access to the vault.",
                "Sneha and I have access to the vault.",
            );
            bad(
                level,
                "Anjali paid Mohit, and Mohit forgot about it.",
                "Mohit paid Anjali, and he forgot about it.",
            );
            bad(
                level,
                "Please send it to Karan before 5.",
                "Please send it to Kabir before 5.",
            );
            bad(
                level,
                "Call me after 6, I am driving.",
                "Call me before 6, I am driving.",
            );
            bad(
                level,
                "Don't buy it unless it's under 500.",
                "Don't buy it, it's under 500.",
            );
        }
    }

    #[test]
    fn dropped_and_added_points_fail_even_at_high() {
        bad(
            High,
            "The hall is booked and the caterer confirmed the menu. The photographer still wants an advance payment by Monday.",
            "The hall is booked and the caterer confirmed the menu.",
        );
        bad(
            High,
            "The launch went well and we got 300 signups.",
            "The launch went well, and we got 300 signups, which shows strong market demand for our innovative product.",
        );
    }

    #[test]
    fn hinglish_is_never_translated() {
        bad(
            High,
            "kal main office ja raha hoon aur phir meeting karunga",
            "I am going to the office tomorrow, and then I will have a meeting.",
        );
        ok(
            High,
            "kal main office ja raha hoon. aur phir. meeting karunga",
            "Kal main office ja raha hoon aur phir meeting karunga.",
        );
    }

    #[test]
    fn answers_fail() {
        bad(
            High,
            "what is the capital of France",
            "The capital of France is Paris, a beautiful city known for the Eiffel Tower.",
        );
        bad(
            Light,
            "send the file",
            "Sure! Here is the cleaned text: send the file",
        );
        bad(Light, "hello", "");
    }
}
