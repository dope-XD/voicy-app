//! Tier 1: decides whether a dictation needs the AI cleanup at all.
//!
//! Most dictations are already clean once the speech model and the tier-0
//! rules are done, so the model only runs when the text shows a pattern the
//! rules can't fix: a self-correction, a spoken list, or a long run-on.

use once_cell::sync::Lazy;
use regex::Regex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// "at 5, actually 6", "Tuesday, no wait, Wednesday", "nahi nahi".
    SelfCorrection,
    /// "first..., second...", "number one", "point two".
    List,
    /// Many words with almost no sentence breaks.
    RunOn,
}

impl Reason {
    pub fn as_str(self) -> &'static str {
        match self {
            Reason::SelfCorrection => "self-correction",
            Reason::List => "list",
            Reason::RunOn => "run-on",
        }
    }
}

static CORRECTION: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?i)(?:[,.]\s*|\b)(?:actually|no wait|wait no|sorry,? i mean|i mean|i meant|scratch that|let me rephrase|or rather|correction|nahi nahi|nahin nahin|matlab|mera matlab|galti se|i'm sorry|no no)\b",
    )
    .expect("valid regex")
});

static LIST: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?i)\b(?:first(?:ly)?\b.{1,200}\bsecond(?:ly)?|number one\b.{1,200}\bnumber two|point one\b.{1,200}\bpoint two|one,.{1,80}\btwo,.{1,80}\bthree|bullet points?|pehla.{1,200}\bdoosra|step one\b.{1,200}\bstep two)",
    )
    .expect("valid regex")
});

const RUN_ON_WORDS: usize = 45;

pub fn needs_ai(text: &str) -> Option<Reason> {
    if CORRECTION.is_match(text) {
        return Some(Reason::SelfCorrection);
    }
    if LIST.is_match(text) {
        return Some(Reason::List);
    }
    let words = text.split_whitespace().count();
    let breaks = text.matches(['.', '?', '!', '\n']).count();
    if words >= RUN_ON_WORDS && breaks * 25 < words {
        return Some(Reason::RunOn);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_text_skips_the_model() {
        assert_eq!(needs_ai("Can you send me the deck before 5?"), None);
        assert_eq!(needs_ai("Kal meeting hai, slides ready rakhna."), None);
    }

    #[test]
    fn self_corrections_go_to_the_model() {
        assert_eq!(
            needs_ai("Let's meet at 5, actually 6."),
            Some(Reason::SelfCorrection)
        );
        assert_eq!(
            needs_ai("Tuesday no wait Wednesday"),
            Some(Reason::SelfCorrection)
        );
        assert_eq!(
            needs_ai("Kal chalenge nahi nahi parso chalenge"),
            Some(Reason::SelfCorrection)
        );
    }

    #[test]
    fn lists_go_to_the_model() {
        assert_eq!(
            needs_ai("Three things first the budget second the hiring plan and third the launch"),
            Some(Reason::List)
        );
    }

    #[test]
    fn long_run_ons_go_to_the_model() {
        let text =
            "so I was thinking we could maybe move the meeting to later in the week because \
            the client is traveling and they said they would be back on thursday and then we can \
            also review the contract and the pricing and the timelines with everyone together";
        assert_eq!(needs_ai(text), Some(Reason::RunOn));
    }
}
