//! Exact fixes for the grammar mistakes people make most often when
//! speaking, especially in Indian English: "since three years", "I am
//! agree", "didn't came", "discussed about". They run instantly and work
//! without the AI model, which then has less to fix.
//!
//! Every rule is a fixed English phrase matched on word boundaries, so
//! Hinglish and Hindi text are never touched.

use once_cell::sync::Lazy;
use regex::{Captures, Regex};

/// Past forms that follow "did"/"didn't", and their base forms.
const PAST_TO_BASE: &[(&str, &str)] = &[
    ("came", "come"),
    ("went", "go"),
    ("did", "do"),
    ("saw", "see"),
    ("gave", "give"),
    ("took", "take"),
    ("made", "make"),
    ("got", "get"),
    ("told", "tell"),
    ("said", "say"),
    ("sent", "send"),
    ("wrote", "write"),
    ("knew", "know"),
    ("ate", "eat"),
    ("bought", "buy"),
    ("brought", "bring"),
    ("thought", "think"),
    ("found", "find"),
    ("left", "leave"),
    ("met", "meet"),
    ("paid", "pay"),
    ("kept", "keep"),
    ("felt", "feel"),
    ("heard", "hear"),
    ("began", "begin"),
    ("broke", "break"),
    ("chose", "choose"),
    ("drove", "drive"),
    ("forgot", "forget"),
    ("taught", "teach"),
    ("caught", "catch"),
    ("spent", "spend"),
    ("lost", "lose"),
    ("ran", "run"),
    ("spoke", "speak"),
    ("understood", "understand"),
    ("replied", "reply"),
    ("called", "call"),
    ("received", "receive"),
    ("asked", "ask"),
    ("finished", "finish"),
    ("completed", "complete"),
    ("checked", "check"),
    ("joined", "join"),
    ("reached", "reach"),
    ("started", "start"),
];

/// Nouns English doesn't make plural.
const UNCOUNTABLE: &[(&str, &str)] = &[
    ("informations", "information"),
    ("advices", "advice"),
    ("feedbacks", "feedback"),
    ("equipments", "equipment"),
    ("furnitures", "furniture"),
    ("luggages", "luggage"),
    ("baggages", "baggage"),
    ("softwares", "software"),
    ("hardwares", "hardware"),
    ("datas", "data"),
    ("researches", "research"),
    ("knowledges", "knowledge"),
    ("homeworks", "homework"),
];

struct Rule {
    re: Regex,
    fix: fn(&Captures) -> String,
}

fn rule(pattern: &str, fix: fn(&Captures) -> String) -> Rule {
    Rule {
        re: Regex::new(&format!("(?i){pattern}")).expect("grammar rule"),
        fix,
    }
}

fn base_form(past: &str) -> Option<&'static str> {
    let lower = past.to_lowercase();
    PAST_TO_BASE
        .iter()
        .find(|(p, _)| *p == lower)
        .map(|(_, b)| *b)
}

static RULES: Lazy<Vec<Rule>> = Lazy::new(|| {
    vec![
        // "me and him went" → "he and I went" (only as a sentence's subject,
        // at its start).
        // A "was" right after becomes "were".
        rule(r"(^|[.!?]\s+)me and (him|her|them)\b( was\b)?", |c| {
            let other = match c[2].to_lowercase().as_str() {
                "him" => "he",
                "her" => "she",
                _ => "they",
            };
            let verb = if c.get(3).is_some() { " were" } else { "" };
            format!("{}{other} and I{verb}", &c[1])
        }),
        rule(r"(^|[.!?]\s+)me and (my|our) (\w+)\b( was\b)?", |c| {
            let verb = if c.get(4).is_some() { " were" } else { "" };
            format!("{}{} {} and I{verb}", &c[1], &c[2], &c[3])
        }),
        // "since three years" → "for three years" (a length of time, not a
        // starting point).
        rule(
            r"\bsince ((?:\d+|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|fifteen|twenty|thirty|a few|a couple of|few|many|several|so many) (?:years?|months?|weeks?|days?|hours?|minutes?))\b",
            |c| format!("for {}", &c[1]),
        ),
        // "I am agree" → "I agree"; "we are not agree" → "we don't agree".
        rule(r"\b(i) am not agree\b", |c| {
            format!("{} don't agree", &c[1])
        }),
        rule(r"\b(we|they|you) are not agree\b", |c| {
            format!("{} don't agree", &c[1])
        }),
        rule(r"\b(he|she) is not agree\b", |c| {
            format!("{} doesn't agree", &c[1])
        }),
        rule(r"\b(i) am agree\b", |c| format!("{} agree", &c[1])),
        rule(r"\b(we|they|you) are agree\b", |c| {
            format!("{} agree", &c[1])
        }),
        rule(r"\b(he|she) is agree\b", |c| format!("{} agrees", &c[1])),
        // "discussed about the budget" → "discussed the budget".
        rule(r"\b(discuss(?:ed|es|ing)?) about\b", |c| c[1].to_string()),
        // "didn't came" → "didn't come".
        rule(r"\b(didn'?t|did not|did) (\w+)\b", |c| {
            match base_form(&c[2]) {
                Some(base) => format!("{} {base}", fix_didnt(&c[1])),
                None => c[0].to_string(),
            }
        }),
        // "should of" → "should have".
        rule(r"\b(should|could|would|must|might) of\b", |c| {
            format!("{} have", &c[1])
        }),
        // "by end of day" → "by the end of the day".
        rule(r"\bby end of (?:the )?day\b", |_| {
            "by the end of the day".to_string()
        }),
        // "there is many reasons" → "there are many reasons".
        rule(
            r"\b(there) is (many|several|so many|a lot of|lots of|few|two|three|four|five|multiple|various)\b",
            |c| format!("{} are {}", &c[1], &c[2]),
        ),
        // "he don't" → "he doesn't".
        rule(r"\b(he|she|it) (?:don'?t|do not)\b", |c| {
            format!("{} doesn't", &c[1])
        }),
        // "we was" → "we were".
        rule(r"\b(we|they|you) was\b", |c| format!("{} were", &c[1])),
        // "more better" → "better".
        rule(
            r"\bmore (better|worse|easier|faster|bigger|smaller)\b",
            |c| c[1].to_string(),
        ),
        // "cope up with" → "cope with"; "return back" → "return".
        rule(r"\b(cop(?:e|ed|ing)) up with\b", |c| {
            format!("{} with", &c[1])
        }),
        rule(r"\b(return(?:ed|ing|s)?) back\b", |c| c[1].to_string()),
        // "informations" → "information".
        rule(
            r"\b(informations|advices|feedbacks|equipments|furnitures|luggages|baggages|softwares|hardwares|datas|researches|knowledges|homeworks)\b",
            |c| {
                let lower = c[1].to_lowercase();
                UNCOUNTABLE
                    .iter()
                    .find(|(p, _)| *p == lower)
                    .map_or_else(|| c[1].to_string(), |(_, s)| s.to_string())
            },
        ),
    ]
});

/// "didnt" gets its apostrophe on the way through.
fn fix_didnt(did: &str) -> String {
    if did.eq_ignore_ascii_case("didnt") {
        "didn't".to_string()
    } else {
        did.to_string()
    }
}

/// Keeps a capital first letter when the phrase started a sentence.
fn match_case(original: &str, fixed: String) -> String {
    let starts_upper = original.chars().next().is_some_and(char::is_uppercase);
    let mut chars = fixed.chars();
    match chars.next() {
        Some(first) if starts_upper && first.is_lowercase() => {
            first.to_uppercase().chain(chars).collect()
        }
        _ => fixed,
    }
}

pub fn fix(text: &str) -> String {
    let mut out = text.to_string();
    for r in RULES.iter() {
        out =
            r.re.replace_all(&out, |c: &Captures| match_case(&c[0], (r.fix)(c)))
                .into_owned();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::fix;

    #[test]
    fn common_spoken_mistakes_are_fixed() {
        let cases = [
            (
                "she has been working here since three years",
                "she has been working here for three years",
            ),
            ("i am agree with you", "i agree with you"),
            ("I am not agree", "I don't agree"),
            ("we discussed about the budget", "we discussed the budget"),
            ("but he didnt came", "but he didn't come"),
            ("he did not went", "he did not go"),
            ("i should of called", "i should have called"),
            ("send it by end of day", "send it by the end of the day"),
            ("there is many reasons", "there are many reasons"),
            ("he dont like coffee", "he doesn't like coffee"),
            ("we was late", "we were late"),
            (
                "the informations and feedbacks",
                "the information and feedback",
            ),
            ("this is more better", "this is better"),
        ];
        for (input, want) in cases {
            assert_eq!(fix(input), want, "{input}");
        }
    }

    #[test]
    fn me_and_him_as_subject() {
        assert_eq!(fix("me and him went home"), "he and I went home");
        assert_eq!(
            fix("Me and my brother was late"),
            "My brother and I were late"
        );
        assert_eq!(fix("ok. me and her will go"), "ok. she and I will go");
        assert_eq!(fix("call me and him later"), "call me and him later");
    }

    #[test]
    fn sentence_start_keeps_its_capital() {
        assert_eq!(
            fix("Since two days nothing works"),
            "For two days nothing works"
        );
        assert_eq!(fix("There is many ways"), "There are many ways");
    }

    #[test]
    fn correct_english_and_hinglish_are_untouched() {
        for s in [
            "I've lived here since 2019",
            "since Monday the build has failed",
            "did you see it",
            "he did his homework",
            "I didn't go",
            "kal main office ja raha hoon aur phir meeting karunga",
            "there is a problem",
            "it's been a while since we met",
        ] {
            assert_eq!(fix(s), s);
        }
    }
}
