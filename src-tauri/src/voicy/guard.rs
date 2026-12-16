//! Hallucination guard: an AI cleanup may only remove, reorder and punctuate
//! what you said. If it adds words or changes too much, it is thrown away and
//! the rules-only text is used, so quality can never drop below tier 0.

use std::collections::HashSet;

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect()
}

/// List numbering and joiners a cleanup may legitimately introduce.
fn allowed_new(word: &str) -> bool {
    word.chars().all(|c| c.is_ascii_digit())
        || matches!(
            word,
            "and"
                | "or"
                | "the"
                | "a"
                | "an"
                | "to"
                | "is"
                | "are"
                | "of"
                | "i"
                | "it"
                | "s"
                | "was"
                | "were"
                | "be"
                | "has"
                | "have"
                | "for"
                | "in"
                | "on"
                | "at"
                | "with"
                | "that"
                | "this"
                | "will"
                | "do"
                | "does"
                | "aur"
                | "hai"
                | "ki"
                | "ke"
                | "ka"
        )
}

/// Filler and hesitation words a polish may drop.
fn droppable(word: &str) -> bool {
    matches!(
        word,
        "um" | "uh"
            | "umm"
            | "uhm"
            | "er"
            | "erm"
            | "ah"
            | "hmm"
            | "like"
            | "so"
            | "just"
            | "actually"
            | "basically"
            | "okay"
            | "ok"
            | "well"
            | "yeah"
            | "toh"
            | "na"
    )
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

/// Inflections, spelling fixes and grammatical forms of the same word.
fn is_variant(a: &str, b: &str) -> bool {
    let common = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
    strsim::levenshtein(a, b) <= 2 || common >= 4 || same_family(a, b)
}

/// For a pure polish (punctuation and grammar): almost every word you said
/// must still be there. Only fillers and one or two small words may go.
/// How many times the text says "not": negative words, "n't" contractions,
/// and words made negative with a prefix ("dislike", "unhappy") of a word
/// that's in `base` without one.
fn negations(text: &[String], base: &[String]) -> usize {
    const NEGATIVE: &[&str] = &[
        "not", "no", "never", "nothing", "nobody", "none", "neither", "nor", "cannot", "nahi",
        "nahin", "mat",
    ];
    text.iter()
        .filter(|w| {
            NEGATIVE.contains(&w.as_str())
                || w.ends_with("n't")
                || w.ends_with("nt")
                    && [
                        "dont", "didnt", "doesnt", "cant", "wont", "isnt", "wasnt", "arent",
                        "werent", "havent", "hasnt", "shouldnt", "couldnt", "wouldnt",
                    ]
                    .contains(&w.as_str())
                || ["dis", "un", "in", "im", "non"].iter().any(|p| {
                    w.strip_prefix(p).is_some_and(|rest| {
                        rest.len() >= 3
                            && base.iter().any(|b| {
                                b == rest
                                    || (rest.starts_with(b.as_str())
                                        && b.len() >= 3
                                        && rest.len() - b.len() <= 2)
                            })
                    })
                })
        })
        .count()
}

/// Words a speaker uses to mark list items, which a formatter replaces with
/// "1." or "•".
fn list_marker(word: &str) -> bool {
    matches!(
        word,
        // Hinglish counting: pehla/dusra/teesra..., ek/do/teen...
        "pehla"
            | "pehle"
            | "pehli"
            | "dusra"
            | "doosra"
            | "dusri"
            | "doosri"
            | "teesra"
            | "tisra"
            | "teesri"
            | "chautha"
            | "chauthi"
            | "paanchva"
            | "ek"
            | "do"
            | "teen"
            | "chaar"
            | "char"
            | "paanch"
            | "aur"
            | "first"
            | "second"
            | "third"
            | "fourth"
            | "fifth"
            | "sixth"
            | "seventh"
            | "one"
            | "two"
            | "three"
            | "four"
            | "five"
            | "six"
            | "seven"
            | "number"
            | "step"
            | "point"
            | "bullet"
            | "finally"
            | "lastly"
            | "next"
            | "and"
            | "also"
            // Lists spoken without counting: "X then Y and after that Z",
            // "X phir Y uske baad Z".
            | "then"
            | "plus"
            | "after"
            | "that"
            | "phir"
            | "uske"
            | "baad"
            | "things"
            | "few"
            | "a"
            | "there"
            | "are"
    )
}

/// A formatting pass: the same rules as a polish, except that list words
/// ("first", "number two", "and finally") may become "1." or "•".
pub fn accept_format(input: &str, output: &str) -> bool {
    accept_polish_with(input, output, list_marker)
}

pub fn accept_polish(input: &str, output: &str) -> bool {
    accept_polish_with(input, output, |_| false)
}

fn accept_polish_with(input: &str, output: &str, also_droppable: fn(&str) -> bool) -> bool {
    if !accept(input, output) {
        return false;
    }
    // A polish never turns "yes" into "no" or back.
    let (in_words, out_words) = (words(input), words(output));
    if negations(&in_words, &in_words) != negations(&out_words, &in_words) {
        return false;
    }
    let mut remaining: Vec<String> = words(output);
    let mut unmatched = Vec::new();
    for w in words(input) {
        if let Some(i) = remaining.iter().position(|o| *o == w) {
            remaining.swap_remove(i);
        } else {
            unmatched.push(w);
        }
    }
    // A grammar fix changes a word's form ("goes" → "go", "was" → "were"):
    // a close variant still in the output counts as kept.
    let mut dropped = 0;
    for w in unmatched {
        if let Some(i) = remaining.iter().position(|o| is_variant(&w, o)) {
            remaining.swap_remove(i);
        } else if !droppable(&w) && !also_droppable(&w) {
            dropped += 1;
        }
    }
    dropped <= 1 + words(input).len() / 15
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

fn is_hinglish(words: &[String]) -> bool {
    let hits = words
        .iter()
        .filter(|w| HINGLISH.contains(&w.as_str()))
        .count();
    !words.is_empty() && hits * 4 >= words.len()
}

pub fn accept(input: &str, output: &str) -> bool {
    let out = output.trim();
    if out.is_empty() {
        return false;
    }
    let in_words = words(input);
    let out_words = words(out);
    if in_words.is_empty() {
        return false;
    }
    // Cleanup shortens; it never grows much.
    if out_words.len() > in_words.len() + 3 + in_words.len() / 10 {
        return false;
    }
    // Self-corrections can drop a lot, but not most of the text.
    if out_words.len() * 10 < in_words.len() * 3 {
        return false;
    }
    let known: HashSet<&String> = in_words.iter().collect();
    // Hinglish is only punctuated, never translated: no new words at all.
    if is_hinglish(&in_words) {
        return out_words.iter().all(|w| {
            known.contains(w)
                || w.chars().all(|c| c.is_ascii_digit())
                || in_words.iter().any(|i| is_variant(i, w))
        });
    }
    let novel = out_words
        .iter()
        // A different form of a word you said ("dont" → "don't", "goes" →
        // "go") is a correction, not an addition.
        .filter(|w| {
            !known.contains(w) && !allowed_new(w) && !in_words.iter().any(|i| is_variant(i, w))
        })
        .count();
    novel <= 1 + out_words.len() / 20
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faithful_cleanups_pass() {
        assert!(accept("let's meet at 5 actually 6", "Let's meet at 6."));
        assert!(accept(
            "first the budget second the hiring plan third the launch",
            "1. The budget\n2. The hiring plan\n3. The launch"
        ));
    }

    #[test]
    fn polish_may_not_drop_content() {
        assert!(!accept_polish(
            "can you send me the file. that i asked for yesterday",
            "Can you send me the file?"
        ));
        assert!(accept_polish(
            "i think we should move the meeting. to thursday because the client. is traveling",
            "I think we should move the meeting to Thursday because the client is traveling."
        ));
        assert!(accept_polish("um so we was late", "We were late."));
        assert!(accept_polish(
            "so me and him goes to the office yesterday and we was late",
            "So me and him go to the office yesterday and we were late."
        ));
    }

    #[test]
    fn spelling_and_form_fixes_are_not_additions() {
        assert!(accept_polish(
            "i dont know if its going to work",
            "I don't know if it's going to work."
        ));
        assert!(accept_polish(
            "he dont like coffee but he like tea",
            "He doesn't like coffee, but he likes tea."
        ));
    }

    #[test]
    fn grammar_word_families_are_kept_words() {
        assert!(accept_polish(
            "me and him goes to the office yesterday and we was late",
            "He and I went to the office yesterday, and we were late."
        ));
        assert!(accept_polish(
            "there is many reasons why this dont work",
            "There are many reasons why this doesn't work."
        ));
    }

    #[test]
    fn hinglish_is_never_translated() {
        assert!(!accept_polish(
            "kal main office ja raha hoon aur phir meeting karunga",
            "Kal main office ja raha hoon. Aur phir, I will have a meeting."
        ));
        assert!(accept_polish(
            "kal main office ja raha hoon. aur phir. meeting karunga",
            "Kal main office ja raha hoon aur phir meeting karunga."
        ));
    }

    #[test]
    fn list_words_may_become_numbers() {
        assert!(accept_format(
            "groceries ke liye pehla doodh dusra bread aur teesra anda",
            "Groceries ke liye:\n1. Doodh\n2. Bread\n3. Anda"
        ));
        let spoken =
            "the agenda first budget review second hiring plan and finally the launch date";
        let formatted = "The agenda:\n1. Budget review\n2. Hiring plan\n3. The launch date";
        assert!(accept_format(spoken, formatted));
        assert!(!accept_format(
            spoken,
            "The agenda:\n1. Budget review\n2. Hiring plan"
        ));
        // Lists said without counting.
        assert!(accept_format(
            "today I have to call the bank then send the invoice to Rahul and after that book the flights",
            "Today I have to:\n1. Call the bank\n2. Send the invoice to Rahul\n3. Book the flights"
        ));
        assert!(accept_format(
            "aaj bank jaana hai phir report finish karni hai uske baad gym jaana hai",
            "Aaj:\n1. Bank jaana hai\n2. Report finish karni hai\n3. Gym jaana hai"
        ));
    }

    #[test]
    fn meaning_flips_fail() {
        assert!(!accept_polish(
            "he doesn't like coffee but he like tea",
            "He doesn't like coffee but he dislikes tea."
        ));
        assert!(!accept_polish(
            "i can come tomorrow",
            "I can't come tomorrow."
        ));
        assert!(!accept_polish("it is not ready", "It is ready."));
        assert!(accept_polish("he dont like tea", "He doesn't like tea."));
        assert!(accept_polish("i do not agree", "I don't agree."));
    }

    #[test]
    fn answers_and_additions_fail() {
        assert!(!accept(
            "what is the capital of France",
            "The capital of France is Paris, a beautiful city known for the Eiffel Tower."
        ));
        assert!(!accept(
            "send the file",
            "Sure! Here is the cleaned text: send the file"
        ));
        assert!(!accept("hello", ""));
    }
}
