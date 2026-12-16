//! Tier 0: deterministic cleanup that runs on every dictation in ~1 ms.
//! Anything that needs judgement (self-corrections, lists) is left to the
//! gated AI pass; these rules only do what is never wrong.

use once_cell::sync::Lazy;
use regex::{Captures, Regex};

use super::config::Tone;
use super::store::{Replacement, Snippet};

/// Short function words people stutter on. Content words are never collapsed:
/// "very very", "jaldi jaldi" and "bye bye" are deliberate.
const STUTTER_WORDS: &[&str] = &[
    "the", "a", "an", "i", "to", "and", "is", "it", "we", "you", "of", "in", "that", "this", "so",
    "but", "my", "on", "for", "with", "be", "he", "she", "they", "main", "mai", "hum", "ki", "ke",
    "ka", "ko", "se", "mein", "toh",
];

static WORD: Lazy<Regex> = Lazy::new(|| Regex::new(r"\p{L}+").expect("valid regex"));

/// "the the cat" → "the cat"; "I I I think" → "I think".
pub fn collapse_stutters(text: &str) -> String {
    let words: Vec<regex::Match> = WORD.find_iter(text).collect();
    let mut drop_ranges: Vec<(usize, usize)> = Vec::new();
    for pair in words.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let gap = &text[a.end()..b.start()];
        let only_space = gap.chars().all(|c| c.is_whitespace() || c == ',');
        let same = a.as_str().eq_ignore_ascii_case(b.as_str());
        if only_space
            && !gap.is_empty()
            && same
            && STUTTER_WORDS.contains(&a.as_str().to_lowercase().as_str())
        {
            // Drop the gap and the repeated word.
            drop_ranges.push((a.end(), b.end()));
        }
    }
    if drop_ranges.is_empty() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut pos = 0;
    for (start, end) in drop_ranges {
        out.push_str(&text[pos..start]);
        pos = end;
    }
    out.push_str(&text[pos..]);
    out
}

struct VoiceCommand {
    re: Regex,
    replacement: &'static str,
}

/// Spoken formatting. Each pattern swallows the punctuation the speech model
/// tends to put around the spoken word ("Hello, comma, how" → "Hello, how").
static VOICE_COMMANDS: Lazy<Vec<VoiceCommand>> = Lazy::new(|| {
    let cmd = |pattern: &str, replacement: &'static str| VoiceCommand {
        re: Regex::new(pattern).expect("valid voice command regex"),
        replacement,
    };
    vec![
        cmd(
            r"(?i)[\s,.;:]*\b(?:new paragraph|next paragraph|naya para(?:graph)?|nayi para)\b[\s,.;:]*",
            "\n\n",
        ),
        cmd(r"(?i)[\s,.;:]*\bskip a line\b[\s,.;:]*", "\n\n"),
        cmd(
            r"(?i)[\s,.;:]*\b(?:new line|next line|line break|nayi line|agli line)\b[\s,.;:]*",
            "\n",
        ),
        // "bullet point milk bullet point eggs" -> a bullet per item. Plain
        // "bullet" alone isn't a command: "bullet train".
        cmd(
            r"(?i)[\s,.;:]*\b(?:bullet point|new bullet|next bullet)\b[\s,.;:]*",
            "\n- ",
        ),
        cmd(r"(?i)[\s,.;:]*\bquestion mark\b[\s,.;:]*", "? "),
        cmd(
            r"(?i)[\s,.;:]*\bexclamation (?:mark|point)\b[\s,.;:]*",
            "! ",
        ),
        cmd(r"(?i)[\s,.;:]*\bfull stop\b[\s,.;:]*", ". "),
        // "period" is also a word ("the trial period"), so only where a
        // sentence ends: before a line break or at the very end. The format
        // model handles the rest from context.
        cmd(r"(?i)[ \t,]*\bperiod\b[ \t.]*(\n|$)", ".$1"),
        cmd(r"(?i)[\s,.;:]*\bcomma\b[\s,.;:]*", ", "),
        cmd(r"(?i)[\s,]*\bsemi ?colon\b[\s,]*", "; "),
        cmd(r"(?i)[\s,]*\bcolon\b[\s,]*", ": "),
        cmd(
            r"(?i)[\s,]*\b(?:em dash|dash dash|long dash)\b[\s,]*",
            " \u{2014} ",
        ),
        cmd(r"(?i)[\s,]*\b(?:ellipsis|dot dot dot)\b[\s,]*", "\u{2026} "),
        // Quotes and brackets hug their contents: marks first, spacing below.
        cmd(
            r"(?i)[\s,]*\b(?:open quotes?|begin quote|start quote)\b[\s,]*",
            " \u{E000}",
        ),
        cmd(
            r"(?i)[\s,]*\b(?:close quotes?|end quote|unquote)\b",
            "\u{E001} ",
        ),
        cmd(
            r"(?i)[\s,]*\b(?:open (?:bracket|paren|parenthesis))\b[\s,]*",
            " \u{E002}",
        ),
        cmd(
            r"(?i)[\s,]*\b(?:close (?:bracket|paren|parenthesis))\b",
            "\u{E003} ",
        ),
    ]
});

static HUG: Lazy<[(Regex, &'static str); 4]> = Lazy::new(|| {
    [
        (Regex::new("\u{E000}[ \t]*").unwrap(), "\""),
        (Regex::new("[ \t]*\u{E001}").unwrap(), "\""),
        (Regex::new("\u{E002}[ \t]*").unwrap(), "("),
        (Regex::new("[ \t]*\u{E003}").unwrap(), ")"),
    ]
});

pub fn apply_voice_commands(text: &str) -> String {
    let mut out = text.to_string();
    for c in VOICE_COMMANDS.iter() {
        out = c.re.replace_all(&out, c.replacement).into_owned();
    }
    for (re, mark) in HUG.iter() {
        out = re.replace_all(&out, *mark).into_owned();
    }
    out
}

static SPACE_BEFORE_PUNCT: Lazy<Regex> = Lazy::new(|| Regex::new(r"[ \t]+([,.!?;:])").unwrap());
static MULTI_SPACE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[ \t]{2,}").unwrap());
static SPACE_AROUND_NEWLINE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[ \t]*\n[ \t]*").unwrap());
static DOUBLE_PUNCT: Lazy<Regex> = Lazy::new(|| Regex::new(r"([,.!?])[,.]+").unwrap());

/// Spacing and capitalization fixes after other rules moved things around.
pub fn tidy(text: &str) -> String {
    let mut out = SPACE_AROUND_NEWLINE.replace_all(text, "\n").into_owned();
    out = SPACE_BEFORE_PUNCT.replace_all(&out, "$1").into_owned();
    out = DOUBLE_PUNCT.replace_all(&out, "$1").into_owned();
    out = MULTI_SPACE.replace_all(&out, " ").into_owned();
    let out = out.trim_matches(|c: char| c == ' ' || c == ',').to_string();
    capitalize_after_breaks(&out)
}

/// Capitalizes the first letter of the text and of every line.
/// A list marker ("- ", "• ", "2. ") at a line start keeps the item's first
/// letter capitalized too.
fn capitalize_after_breaks(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut cap_next = true;
    let mut line_start = true;
    for c in text.chars() {
        if cap_next && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            cap_next = false;
            line_start = false;
            continue;
        }
        if c == '\n' {
            cap_next = true;
            line_start = true;
        } else if line_start
            && (matches!(c, '-' | '\u{2022}' | '*' | '.' | ')') || c.is_ascii_digit())
        {
            // still in the marker
        } else if !c.is_whitespace() {
            cap_next = false;
            line_start = false;
        }
        out.push(c);
    }
    out
}

/// Applies a tone to finished text. Formal leaves it untouched.
pub fn apply_tone(text: &str, tone: Tone) -> String {
    match tone {
        Tone::Formal => text.to_string(),
        Tone::Casual => drop_final_period(text),
        Tone::VeryCasual => lowercase_sentence_starts(&drop_final_period(text)),
    }
}

fn drop_final_period(text: &str) -> String {
    let trimmed = text.trim_end();
    if trimmed.ends_with('.') && !trimmed.ends_with("..") {
        trimmed[..trimmed.len() - 1].to_string()
    } else {
        trimmed.to_string()
    }
}

fn lowercase_sentence_starts(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut at_start = true;
    for (i, &c) in chars.iter().enumerate() {
        if at_start && c.is_alphabetic() {
            // Keep "I" and acronyms/names in caps ("NASA", "I'm").
            let next = chars.get(i + 1).copied().unwrap_or(' ');
            let is_pronoun_i = c == 'I' && !next.is_alphabetic();
            let is_acronym = next.is_uppercase();
            if is_pronoun_i || is_acronym {
                out.push(c);
            } else {
                out.extend(c.to_lowercase());
            }
            at_start = false;
            continue;
        }
        if matches!(c, '.' | '!' | '?' | '\n') {
            at_start = true;
        } else if !c.is_whitespace() {
            at_start = false;
        }
        out.push(c);
    }
    out
}

fn boundary_regex(phrase: &str) -> Option<Regex> {
    let escaped = regex::escape(phrase.trim());
    if escaped.is_empty() {
        return None;
    }
    Regex::new(&format!(
        r"(?i)(^|[^\p{{L}}\p{{N}}])({escaped})($|[^\p{{L}}\p{{N}}])"
    ))
    .ok()
}

/// Your dictionary: whole-word, case-insensitive. Returns the ids that fired.
pub fn apply_replacements(text: &str, replacements: &[Replacement]) -> (String, Vec<i64>) {
    let mut out = text.to_string();
    let mut fired = Vec::new();
    // Longest first, so "get hub desktop" wins over "get hub".
    let mut sorted: Vec<&Replacement> = replacements.iter().collect();
    sorted.sort_by_key(|r| std::cmp::Reverse(r.heard.len()));
    for r in sorted {
        let Some(re) = boundary_regex(&r.heard) else {
            continue;
        };
        if !re.is_match(&out) {
            continue;
        }
        // Twice: adjacent matches share a boundary character.
        for _ in 0..2 {
            out = re
                .replace_all(&out, |c: &Captures| {
                    format!("{}{}{}", &c[1], r.written, &c[3])
                })
                .into_owned();
        }
        fired.push(r.id);
    }
    (out, fired)
}

/// Snippets: saying a trigger types its expansion. A dictation that is only
/// the trigger becomes only the expansion.
pub fn apply_snippets(text: &str, snippets: &[Snippet]) -> String {
    let bare = |s: &str| {
        s.trim()
            .trim_end_matches(|c: char| c.is_ascii_punctuation())
            .to_lowercase()
    };
    for s in snippets {
        if bare(text) == bare(&s.trigger) {
            return s.expansion.clone();
        }
    }
    let mut out = text.to_string();
    for s in snippets {
        if let Some(re) = boundary_regex(&s.trigger) {
            out = re
                .replace_all(&out, |c: &Captures| {
                    format!("{}{}{}", &c[1], s.expansion, &c[3])
                })
                .into_owned();
        }
    }
    out
}

static LONE_I: Lazy<Regex> = Lazy::new(|| Regex::new(r"\bi('m|'ve|'ll|'d)?\b").unwrap());
static SENTENCE_START: Lazy<Regex> = Lazy::new(|| Regex::new(r"([.!?]\s+)(\p{Ll})").unwrap());
static LIST_LINE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\s*(\d+[.)]|[-•*])\s").unwrap());

/// Words that open a question (English and Hinglish).
const QUESTION_START: &[&str] = &[
    "what", "why", "how", "when", "where", "who", "whom", "whose", "which", "can", "could",
    "would", "should", "will", "shall", "is", "are", "am", "was", "were", "do", "does", "did",
    "have", "has", "may", "kya", "kyun", "kyon", "kaise", "kab", "kahan", "kaun", "kitna", "kitne",
    "kitni", "kis", "kisne",
];

/// Sentence mechanics that are never wrong, for when the AI polish doesn't
/// run: capital "I", a capital after every full stop, and a closing full stop
/// or question mark.
pub fn punctuate(text: &str) -> String {
    let mut out = LONE_I
        .replace_all(text, |c: &Captures| {
            format!("I{}", c.get(1).map_or("", |m| m.as_str()))
        })
        .into_owned()
        .replace("I.e.", "i.e.");
    out = SENTENCE_START
        .replace_all(&out, |c: &Captures| {
            format!("{}{}", &c[1], c[2].to_uppercase())
        })
        .into_owned();
    let trimmed = out.trim_end().trim_end_matches([',', ';', ':']).to_string();
    let last_line = trimmed.rsplit('\n').next().unwrap_or("");
    let words = trimmed.split_whitespace().count();
    let ends_open = trimmed
        .chars()
        .last()
        .is_some_and(|c| c.is_alphanumeric() || c == ')' || c == '"');
    // An email sign-off ("Thanks,\nRahul") ends without a full stop.
    let lines: Vec<&str> = trimmed.lines().collect();
    let sign_off = lines.len() >= 2
        && lines[lines.len() - 2].trim_end().ends_with(',')
        && last_line.split_whitespace().count() <= 3;
    if words >= 2 && ends_open && !LIST_LINE.is_match(last_line) && !sign_off {
        let sentence = last_line
            .rsplit(['.', '!', '?'])
            .next()
            .unwrap_or(last_line)
            .trim()
            .to_lowercase();
        let first = sentence.split_whitespace().next().unwrap_or("");
        let last = sentence.split_whitespace().last().unwrap_or("");
        let question = QUESTION_START.contains(&first) || last == "kya" || last == "na";
        return format!("{trimmed}{}", if question { "?" } else { "." });
    }
    trimmed
}

/// The whole tier-0 pass, before the AI gate.
pub fn run(text: &str, remove_fillers: bool, voice_commands: bool) -> String {
    let mut out = text.to_string();
    if remove_fillers {
        out = collapse_stutters(&out);
    }
    if voice_commands {
        out = apply_voice_commands(&out);
    }
    tidy(&super::grammar::fix(&out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rep(id: i64, heard: &str, written: &str) -> Replacement {
        Replacement {
            id,
            heard: heard.into(),
            written: written.into(),
            source: "manual".into(),
            seen: 1,
            active: true,
            hits: 0,
            created: 0,
        }
    }

    #[test]
    fn stutters_collapse_but_emphasis_stays() {
        assert_eq!(
            collapse_stutters("I I think the the plan works"),
            "I think the plan works"
        );
        assert_eq!(collapse_stutters("very very good"), "very very good");
        assert_eq!(collapse_stutters("jaldi jaldi karo"), "jaldi jaldi karo");
    }

    #[test]
    fn voice_commands() {
        assert_eq!(
            run("Hello, comma, how are you", true, true),
            "Hello, how are you"
        );
        assert_eq!(
            run("Dear team new line thanks", true, true),
            "Dear team\nThanks"
        );
        assert_eq!(run("Is it ready question mark", true, true), "Is it ready?");
        assert_eq!(
            run("First point. New paragraph. Second point.", true, true),
            "First point\n\nSecond point."
        );
    }

    #[test]
    fn more_spoken_punctuation() {
        let r = |t| run(t, true, true);
        assert_eq!(
            r("Two things colon milk and eggs"),
            "Two things: milk and eggs"
        );
        assert_eq!(r("I came semicolon I saw"), "I came; I saw");
        assert_eq!(r("It works em dash mostly"), "It works \u{2014} mostly");
        assert_eq!(r("Wait dot dot dot what"), "Wait\u{2026} what");
        assert_eq!(
            r("He said open quote ship it close quote and left"),
            "He said \"ship it\" and left"
        );
        assert_eq!(
            r("The deadline open bracket Friday close bracket is fixed"),
            "The deadline (Friday) is fixed"
        );
        assert_eq!(r("See you tomorrow period"), "See you tomorrow.");
        assert_eq!(r("Done period new line Thanks"), "Done.\nThanks");
        // "period" as a word stays.
        assert_eq!(
            r("The trial period ends Monday"),
            "The trial period ends Monday"
        );
        assert_eq!(r("Line one line break line two"), "Line one\nLine two");
        assert_eq!(r("Hi skip a line Thanks"), "Hi\n\nThanks");
    }

    #[test]
    fn spoken_bullets() {
        assert_eq!(
            run(
                "We need bullet point milk bullet point eggs next bullet bread",
                true,
                true
            ),
            "We need\n- Milk\n- Eggs\n- Bread"
        );
        // "bullet" on its own is a word.
        assert_eq!(
            run("We took the bullet train", true, true),
            "We took the bullet train"
        );
    }

    #[test]
    fn email_sign_off_has_no_full_stop() {
        assert_eq!(
            punctuate("Hi Priya,\n\nThe draft is ready.\n\nThanks,\nRahul"),
            "Hi Priya,\n\nThe draft is ready.\n\nThanks,\nRahul"
        );
        assert_eq!(
            punctuate("I will call you, then\nwe can talk about it"),
            "I will call you, then\nwe can talk about it."
        );
    }

    #[test]
    fn punctuation_basics() {
        assert_eq!(punctuate("i think it works"), "I think it works.");
        assert_eq!(
            punctuate("sounds good. see you then"),
            "Sounds good. See you then.".replacen("S", "s", 1)
        );
        assert_eq!(punctuate("can you send it"), "can you send it?");
        assert_eq!(
            punctuate("tum kal aa rahe ho kya"),
            "tum kal aa rahe ho kya?"
        );
        assert_eq!(punctuate("Done."), "Done.");
        assert_eq!(punctuate("ok"), "ok");
        assert_eq!(punctuate("Agenda:\n1. Budget"), "Agenda:\n1. Budget");
        assert_eq!(punctuate("we met, i'm sure"), "we met, I'm sure.");
    }

    #[test]
    fn tones() {
        assert_eq!(apply_tone("See you at 5.", Tone::Formal), "See you at 5.");
        assert_eq!(apply_tone("See you at 5.", Tone::Casual), "See you at 5");
        assert_eq!(
            apply_tone("Sounds good. See you at 5.", Tone::VeryCasual),
            "sounds good. see you at 5"
        );
        assert_eq!(
            apply_tone("I am in. NASA called.", Tone::VeryCasual),
            "I am in. NASA called"
        );
        assert_eq!(apply_tone("Really?", Tone::Casual), "Really?");
    }

    #[test]
    fn replacements_are_whole_word() {
        let reps = vec![rep(1, "get hub", "GitHub"), rep(2, "deepack", "Deepak")];
        let (out, fired) = apply_replacements("Push it to get hub, deepack said.", &reps);
        assert_eq!(out, "Push it to GitHub, Deepak said.");
        assert_eq!(fired.len(), 2);
        let (out, _) = apply_replacements("forget hubris", &reps);
        assert_eq!(out, "forget hubris");
    }

    #[test]
    fn snippets_expand() {
        let s = vec![Snippet {
            id: 1,
            trigger: "my email".into(),
            expansion: "me@example.com".into(),
            created: 0,
        }];
        assert_eq!(apply_snippets("My email.", &s), "me@example.com");
        assert_eq!(
            apply_snippets("Send it to my email please", &s),
            "Send it to me@example.com please"
        );
    }
}
