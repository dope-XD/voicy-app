//! Runs a file of dictations through the real text pipeline, so the formatter
//! is scored on exactly what the app would paste. Used by `voicy-train`:
//!
//! VOICY_GOLDEN_IN=in.jsonl VOICY_GOLDEN_OUT=out.jsonl VOICY_GOLDEN_LEVEL=high \
//!   cargo test --lib golden_run -- --ignored
//!
//! In: {"id", "raw"}, and to test the meaning check alone, "out" and "level".
//! VOICY_GOLDEN_MODEL=none stops after the rules (for making training data).

use super::{config::EditLevel, context::AppCategory, format, guard, rules};

fn level(name: &str) -> EditLevel {
    match name.chars().next() {
        Some('l' | 'L') => EditLevel::Light,
        Some('m' | 'M') => EditLevel::Medium,
        _ => EditLevel::High,
    }
}

#[test]
#[ignore]
fn golden_run() {
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let model = match var("VOICY_GOLDEN_MODEL").as_str() {
        "" => format::MODEL.to_string(),
        m => m.to_string(),
    };
    let input = std::fs::read_to_string(var("VOICY_GOLDEN_IN")).expect("VOICY_GOLDEN_IN");
    let rt = tokio::runtime::Runtime::new().unwrap();
    let mut lines = Vec::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let case: serde_json::Value = serde_json::from_str(line).expect("one JSON object a line");
        let ruled = rules::run(case["raw"].as_str().unwrap_or_default(), true, true);
        let mut row = serde_json::json!({ "id": case["id"], "rules": ruled });
        if let Some(out) = case["out"].as_str() {
            let verdict = guard::check(&ruled, out, level(case["level"].as_str().unwrap_or("h")));
            row["why"] = verdict.err().into();
        } else if model != "none" {
            let started = std::time::Instant::now();
            let level = level(&var("VOICY_GOLDEN_LEVEL"));
            let base = "http://127.0.0.1:11434";
            // VOICY_GOLDEN_WHOLE=1: long texts in one go, to compare.
            let (reply, rejected) = if var("VOICY_GOLDEN_WHOLE").is_empty() {
                rt.block_on(format::run_model(base, &model, &ruled, level, &[]))
            } else {
                rt.block_on(format::run_whole(base, &model, &ruled, level, &[]))
            };
            row["parts"] = super::passages::split(&ruled).len().into();
            row["ms"] = (started.elapsed().as_millis() as u64).into();
            row["accepted"] = reply.is_some().into();
            row["rejected"] = serde_json::json!(rejected);
            let text = reply.map_or(ruled, |r| rules::tidy(&r));
            row["out"] = format::layout(&rules::punctuate(&text), AppCategory::Other, false).into();
        }
        lines.push(row.to_string());
    }
    std::fs::write(var("VOICY_GOLDEN_OUT"), lines.join("\n") + "\n").expect("VOICY_GOLDEN_OUT");
}
