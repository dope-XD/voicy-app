//! Grammar benchmark for the polish step, run against a local Ollama:
//!   cargo test --release --lib grammar_eval -- --ignored --nocapture
//! `VOICY_TEST_MODEL` picks the model (default qwen3:1.7b). Each case has the
//! answer a careful editor would give; scoring compares the words (so comma
//! style can differ) and the end punctuation.

use super::{guard, llm, pipeline, rules};
use std::time::{Duration, Instant};

pub(crate) const CASES: &[(&str, &str)] = &[
    (
        "me and him goes to the office yesterday and we was late",
        "He and I went to the office yesterday, and we were late.",
    ),
    (
        "i dont know if its going to work",
        "I don't know if it's going to work.",
    ),
    (
        "she have been working here since three years",
        "She has been working here for three years.",
    ),
    (
        "can you send me the file. that i asked for yesterday",
        "Can you send me the file that I asked for yesterday?",
    ),
    (
        "there is many reasons why this dont work",
        "There are many reasons why this doesn't work.",
    ),
    (
        "i think we should move the meeting. to thursday because the client. is traveling",
        "I think we should move the meeting to Thursday because the client is traveling.",
    ),
    (
        "lets meet on monday at 5 pm",
        "Let's meet on Monday at 5 pm.",
    ),
    (
        "the team have finished there work and they're report is ready",
        "The team has finished their work, and their report is ready.",
    ),
    (
        "he dont like coffee but he like tea",
        "He doesn't like coffee, but he likes tea.",
    ),
    (
        "where you are going tomorrow",
        "Where are you going tomorrow?",
    ),
    ("i am agree with you", "I agree with you."),
    (
        "kal main office ja raha hoon. aur phir. meeting karunga",
        "Kal main office ja raha hoon aur phir meeting karunga.",
    ),
    (
        "mujhe lagta hai ki yeh idea kaam karega",
        "Mujhe lagta hai ki yeh idea kaam karega.",
    ),
    (
        "please review the document and let me know your feedback by end of day",
        "Please review the document and let me know your feedback by the end of the day.",
    ),
    (
        "we discussed about the budget in the meeting",
        "We discussed the budget in the meeting.",
    ),
    (
        "if i would have known i would have came earlier",
        "If I had known, I would have come earlier.",
    ),
    (
        "the datas shows that sales is increasing",
        "The data shows that sales are increasing.",
    ),
    (
        "thanks for your help i really appreciate it",
        "Thanks for your help. I really appreciate it.",
    ),
    (
        "what time does the store close today",
        "What time does the store close today?",
    ),
    (
        "your going to love this new feature",
        "You're going to love this new feature.",
    ),
    (
        "he said that he will come tomorrow but he didnt came",
        "He said that he would come tomorrow, but he didn't come.",
    ),
    (
        "client ka feedback aa gaya hai design mein do changes karne hain",
        "Client ka feedback aa gaya hai, design mein do changes karne hain.",
    ),
];

pub(crate) fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect()
}

pub(crate) fn end_mark(s: &str) -> Option<char> {
    s.trim_end()
        .chars()
        .last()
        .filter(|c| matches!(c, '.' | '?' | '!'))
}

/// What the app would paste: model output if the guard accepts it, else the
/// rules-only text; then the rules' punctuation pass.
pub(crate) async fn polish(
    model: &str,
    system: &str,
    examples: &[(String, String)],
    input: &str,
) -> (String, bool, Duration, String) {
    let text = rules::run(input, true, true);
    let started = Instant::now();
    let max_tokens = (text.split_whitespace().count() * 2 + 48).min(1024);
    let out = llm::chat(
        "http://127.0.0.1:11434",
        model,
        system,
        examples,
        &text,
        max_tokens,
        Duration::from_secs(90),
    )
    .await
    .unwrap_or_default();
    let took = started.elapsed();
    let ok = guard::check(&text, &out, super::config::EditLevel::Light).is_ok();
    let chosen = if ok { rules::tidy(&out) } else { text };
    (rules::punctuate(&chosen), ok, took, out)
}

#[test]
#[ignore]
fn grammar_eval() {
    let model = std::env::var("VOICY_TEST_MODEL").unwrap_or_else(|_| "qwen3:1.7b".into());
    let examples = pipeline::fixed_examples();
    tauri::async_runtime::block_on(async {
        // Warm the model so timings are steady-state.
        let _ = polish(
            &model,
            pipeline::CLEANUP_SYSTEM,
            &examples,
            "warm up please",
        )
        .await;
        let (mut pass, mut rejected, mut total_ms) = (0, 0, 0u128);
        for (input, expected) in CASES {
            let (got, ok, took, raw) =
                polish(&model, pipeline::CLEANUP_SYSTEM, &examples, input).await;
            total_ms += took.as_millis();
            if !ok {
                rejected += 1;
            }
            let good = words(&got) == words(expected) && end_mark(&got) == end_mark(expected);
            if good {
                pass += 1;
            }
            println!(
                "{} {:>5}ms {}\n      got: {got}\n     want: {expected}",
                if good { "PASS" } else { "FAIL" },
                took.as_millis(),
                if ok {
                    String::new()
                } else {
                    format!("(guard rejected: {raw})")
                }
            );
        }
        println!(
            "\n{model}: {pass}/{} correct, {rejected} rejected by guard, avg {} ms",
            CASES.len(),
            total_ms / CASES.len() as u128
        );
    });
}
