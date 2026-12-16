//! Smart formatting with Voicy's own model: a small Qwen3 fine-tuned only to
//! turn dictation into finished text (punctuation, grammar, paragraphs,
//! bullet and numbered lists, email layout). It needs no instructions or
//! examples in the prompt, so it answers in about 0.1-0.2 s.
//!
//! Two layouts, picked by one word in the prompt:
//! - normal: paragraphs, and lists when the speaker enumerates
//!   ("first ... second ...").
//! - scannable: Focus mode's layout. Short paragraphs (one idea, at most two
//!   sentences), and in-sentence lists of three or more things as bullets.
//!
//! Training data and scripts live outside the app (voicy-train).

use std::time::{Duration, Instant};

use log::{debug, warn};

use super::{context::AppCategory, guard, llm};

/// The Ollama model name Voicy's formatter is installed under.
pub const MODEL: &str = "voicy-format";

/// Below this many words there's nothing to lay out.
pub const MIN_WORDS: usize = 4;

const TIMEOUT: Duration = Duration::from_secs(20);

pub fn installed(models: &[String]) -> bool {
    models
        .iter()
        .any(|m| m == MODEL || m.strip_suffix(":latest") == Some(MODEL))
}

/// The release of the model below. Bump it with the URL and digest to ship a
/// retrained model: installs that have an older one fetch it on launch.
pub const VERSION: u32 = 3;
const GGUF_URL: &str =
    "https://github.com/dope-XD/voicy-format/releases/download/v3/voicy-format-v3.q8_0.gguf";
const GGUF_SHA256: &str = "ce2c96e353f5f9785ee8c12a2786dee606524a75418eada0626cd650d4156b31";

/// The prompt format the model was trained on: plain ChatML, no thinking
/// block (Qwen3's own template would add one).
const TEMPLATE: &str = "{{- range .Messages }}<|im_start|>{{ .Role }}\n{{ .Content }}<|im_end|>\n{{ end }}<|im_start|>assistant\n";

/// Puts the model into Ollama as [`MODEL`]: downloads the GGUF into `dir`
/// (skipped when Ollama already holds that exact file), checks its digest,
/// hands it to Ollama and creates the model with its template and settings.
pub async fn install(base: &str, dir: &std::path::Path) -> Result<(), String> {
    let base = base.trim_end_matches('/');
    let digest = format!("sha256:{GGUF_SHA256}");
    let ollama = reqwest::Client::builder()
        .no_proxy()
        .connect_timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    let blob = format!("{base}/api/blobs/{digest}");
    let have = ollama
        .head(&blob)
        .send()
        .await
        .is_ok_and(|r| r.status().is_success());
    if !have {
        let path = dir.join("voicy-format.gguf.partial");
        download(&path).await?;
        let upload = upload(&ollama, &blob, &path).await;
        let _ = tokio::fs::remove_file(&path).await;
        upload?;
    }
    let resp = ollama
        .post(format!("{base}/api/create"))
        .timeout(Duration::from_secs(300))
        .json(&serde_json::json!({
            "model": MODEL,
            "files": { "voicy-format.gguf": digest },
            "template": TEMPLATE,
            "parameters": {
                "stop": ["<|im_end|>", "<|im_start|>"],
                "temperature": 0,
                "top_k": 1,
                "num_ctx": 2048,
            },
            "stream": false,
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if resp.status().is_success() {
        Ok(())
    } else {
        let status = resp.status();
        Err(format!(
            "Ollama couldn't create {MODEL} ({status}): {}",
            resp.text().await.unwrap_or_default()
        ))
    }
}

/// Streams the GGUF to `path` while hashing it, so a broken or tampered
/// download never reaches Ollama.
async fn download(path: &std::path::Path) -> Result<(), String> {
    use futures_util::StreamExt;
    use sha2::{Digest, Sha256};
    use tokio::io::AsyncWriteExt;

    let resp = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())?
        .get(GGUF_URL)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("download failed: {e}"))?;
    let mut file = tokio::fs::File::create(path)
        .await
        .map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    let mut body = resp.bytes_stream();
    while let Some(chunk) = body.next().await {
        let chunk = chunk.map_err(|e| format!("download failed: {e}"))?;
        hash.update(&chunk);
        file.write_all(&chunk).await.map_err(|e| e.to_string())?;
    }
    file.flush().await.map_err(|e| e.to_string())?;
    let got = format!("{:x}", hash.finalize());
    if got != GGUF_SHA256 {
        let _ = tokio::fs::remove_file(path).await;
        return Err(format!("download is corrupt (sha256 {got})"));
    }
    Ok(())
}

/// Sends the file to Ollama's blob store in 1 MB pieces (it's ~640 MB, too
/// big to hold in memory).
async fn upload(
    ollama: &reqwest::Client,
    blob: &str,
    path: &std::path::Path,
) -> Result<(), String> {
    use tokio::io::AsyncReadExt;

    let file = tokio::fs::File::open(path)
        .await
        .map_err(|e| e.to_string())?;
    let chunks = futures_util::stream::try_unfold(file, |mut f| async move {
        let mut buf = vec![0u8; 1 << 20];
        let n = f.read(&mut buf).await?;
        if n == 0 {
            return Ok(None);
        }
        buf.truncate(n);
        Ok::<_, std::io::Error>(Some((buf, f)))
    });
    let resp = ollama
        .post(blob)
        .timeout(Duration::from_secs(600))
        .body(reqwest::Body::wrap_stream(chunks))
        .send()
        .await
        .map_err(|e| format!("couldn't hand the model to Ollama: {e}"))?;
    if resp.status().is_success() {
        Ok(())
    } else {
        Err(format!("Ollama refused the model file ({})", resp.status()))
    }
}

fn system_prompt(scannable: bool, names: &[String]) -> String {
    let mut system = format!(
        "Format this dictation. mode: {}",
        if scannable { "scannable" } else { "normal" }
    );
    if !names.is_empty() {
        system.push_str("\nnames: ");
        system.push_str(&names.join(", "));
    }
    system
}

/// Formats `text`, or None when the model isn't there, fails, or its output
/// doesn't pass the guard (then the rules-only text is used).
pub async fn run(
    base: &str,
    text: &str,
    scannable: bool,
    // The speaker corrected themselves or spoke a list: words may be dropped.
    rewrite: bool,
    names: &[String],
) -> Option<String> {
    let system = system_prompt(scannable, names);
    let max_tokens = (text.split_whitespace().count() * 2 + 64).min(1536);
    let started = Instant::now();
    match llm::chat(base, MODEL, &system, &[], text, max_tokens, TIMEOUT).await {
        Ok(out) => {
            debug!("Formatted with {MODEL} in {:?}", started.elapsed());
            let ok = if rewrite {
                guard::accept(text, &out)
            } else {
                guard::accept_format(text, &out)
            };
            if ok {
                Some(plain_marks(text, &out))
            } else {
                warn!("Formatter output rejected by the guard; keeping the rules-only text");
                None
            }
        }
        Err(e) => {
            warn!("Formatter failed: {e}");
            None
        }
    }
}

/// The model sometimes turns a plain sentence into "Thanks!" or joins two
/// with "; ". Dictation can't contain either unless the speaker said
/// "exclamation point" or "semicolon" (the rules turn those into marks before
/// the model runs), so marks the input doesn't have become ". ".
fn plain_marks(input: &str, out: &str) -> String {
    let mut s = out.to_string();
    if !input.contains('!') {
        s = s.replace('!', ".");
    }
    if !input.contains(';') {
        let mut fixed = String::with_capacity(s.len());
        let mut rest = s.as_str();
        while let Some(i) = rest.find("; ") {
            fixed.push_str(&rest[..i]);
            fixed.push_str(". ");
            rest = &rest[i + 2..];
            let mut chars = rest.chars();
            if let Some(c) = chars.next() {
                fixed.extend(c.to_uppercase());
                rest = chars.as_str();
            }
        }
        fixed.push_str(rest);
        s = fixed;
    }
    s
}

/// Bullets as "•" for apps that show text as typed (chat, email, docs).
/// Code editors and Markdown note apps keep "- ", which they render as a list.
/// The last step for every dictation that isn't code: [`finish`], the email
/// shape, short paragraphs in the Scannable layout, then bullets drawn as "•".
pub fn layout(text: &str, category: AppCategory, scannable: bool) -> String {
    if category == AppCategory::Code {
        return text.to_string();
    }
    let mut out = email_shape(&finish(text));
    if scannable {
        out = short_paragraphs(&out);
    }
    render_bullets(&out, category)
}

const GREETINGS: [&str; 7] = [
    "hi ",
    "hey ",
    "hello ",
    "dear ",
    "hii ",
    "namaste ",
    "good morning ",
];

/// A message that ends in a sign-off ("Thanks,\nRahul") is an email: the
/// greeting gets its own line and the body sits between blank lines. Only
/// line breaks change.
fn email_shape(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let n = lines.len();
    if n < 2 {
        return text.to_string();
    }
    let short = |l: &str| (1..=3).contains(&l.split_whitespace().count());
    let (closing, name) = (lines[n - 2].trim(), lines[n - 1].trim());
    if !(closing.ends_with(',')
        && short(closing)
        && short(name)
        && !name.ends_with(['.', '?', '!']))
    {
        return text.to_string();
    }
    let mut body: Vec<String> = lines[..n - 2].iter().map(|l| l.to_string()).collect();
    while body.last().is_some_and(|l| l.trim().is_empty()) {
        body.pop();
    }
    if body.is_empty() {
        return text.to_string();
    }
    // "Hi Priya, hope you're well." -> "Hi Priya," / "" / "Hope you're well."
    let first = body[0].clone();
    let lower = first.to_lowercase();
    if GREETINGS.iter().any(|g| lower.starts_with(g)) {
        if let Some(comma) = first.find(", ") {
            let greeting = &first[..=comma];
            let rest = first[comma + 2..].trim();
            if greeting.split_whitespace().count() <= 4 && !rest.is_empty() {
                body.splice(
                    0..1,
                    [greeting.to_string(), String::new(), capitalize(rest)],
                );
            }
        } else if first.split_whitespace().count() <= 4
            && first.ends_with(',')
            && body.get(1).is_some_and(|l| !l.trim().is_empty())
        {
            body.insert(1, String::new());
        }
    }
    format!("{}\n\n{closing}\n{name}", body.join("\n"))
}

/// Scannable: a paragraph of three or more sentences becomes short
/// paragraphs of at most two. Lists, greetings and sign-offs are left alone.
fn short_paragraphs(text: &str) -> String {
    let mut out = Vec::new();
    for line in text.split('\n') {
        let sentences = split_sentences(line);
        if sentences.len() < 3 || !matches!(parse_line(line), Line::Text(_)) {
            out.push(line.to_string());
            continue;
        }
        for (i, pair) in sentences.chunks(2).enumerate() {
            if i > 0 {
                out.push(String::new());
            }
            out.push(pair.join(" "));
        }
    }
    out.join("\n")
}

fn split_sentences(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut start = 0;
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    for (k, &(i, c)) in chars.iter().enumerate() {
        if !matches!(c, '.' | '!' | '?') {
            continue;
        }
        // A sentence ends at the mark when a space and a capital or digit follow.
        let next = chars.get(k + 1).map(|x| x.1);
        let after = chars.get(k + 2).map(|x| x.1);
        if next == Some(' ') && after.is_some_and(|a| a.is_uppercase() || a.is_ascii_digit()) {
            out.push(line[start..=i].trim().to_string());
            start = i + 1;
        }
    }
    let rest = line[start..].trim();
    if !rest.is_empty() {
        out.push(rest.to_string());
    }
    out
}

enum Line {
    Blank,
    Text(String),
    Item { numbered: bool, body: String },
}

fn parse_line(line: &str) -> Line {
    let t = line.trim();
    if t.is_empty() {
        return Line::Blank;
    }
    for marker in ["- ", "* ", "\u{2022} ", "\u{2013} "] {
        if let Some(body) = t.strip_prefix(marker) {
            return Line::Item {
                numbered: false,
                body: body.trim().to_string(),
            };
        }
    }
    let digits = t.chars().take_while(|c| c.is_ascii_digit()).count();
    if (1..=2).contains(&digits) {
        let rest = &t[digits..];
        if let Some(body) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return Line::Item {
                numbered: true,
                body: body.trim().to_string(),
            };
        }
    }
    Line::Text(t.to_string())
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Voicy's own finishing pass, after the formatter or cleanup model and
/// independent of it. Plain code, well under a millisecond, and it never
/// changes a word, only layout:
/// - list markers made consistent: "-" bullets, "1." numbers counted 1, 2, 3
/// - every item capitalized; short items lose a stray full stop or comma
/// - the line that introduces a list ends with a colon
/// - no blank lines inside a list, one blank line between a list and the
///   paragraph after it, never more than one blank line anywhere
pub fn finish(text: &str) -> String {
    let lines: Vec<Line> = text.lines().map(parse_line).collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        match &lines[i] {
            Line::Blank => {
                if out.last().is_some_and(|l| !l.is_empty()) {
                    out.push(String::new());
                }
                i += 1;
            }
            Line::Text(t) => {
                out.push(t.clone());
                i += 1;
            }
            Line::Item { numbered, .. } => {
                let numbered = *numbered;
                // The list runs over blank lines between items.
                let mut items = Vec::new();
                while i < lines.len() {
                    match &lines[i] {
                        Line::Item { body, .. } => items.push(body.clone()),
                        Line::Blank => {}
                        Line::Text(_) => break,
                    }
                    i += 1;
                }
                // The introducing line sits right above the list.
                while out.last().is_some_and(|l| l.is_empty()) {
                    out.pop();
                }
                if let Some(lead) = out.last_mut() {
                    *lead = lead_with_colon(lead);
                }
                let short = items
                    .iter()
                    .all(|it| it.split_whitespace().count() <= 10 && !it.contains(". "));
                for (n, item) in items.iter().enumerate() {
                    let mut body = capitalize(item);
                    if short {
                        while body.ends_with(['.', ',', ';']) && !body.ends_with("...") {
                            body.pop();
                        }
                    }
                    out.push(if numbered {
                        format!("{}. {body}", n + 1)
                    } else {
                        format!("- {body}")
                    });
                }
                if i < lines.len() {
                    out.push(String::new());
                }
            }
        }
    }
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    out.join("\n")
}

fn lead_with_colon(lead: &str) -> String {
    let t = lead.trim_end();
    // A greeting ("Hi Priya,") or a list item isn't a lead.
    if matches!(parse_line(t), Line::Item { .. }) {
        return t.to_string();
    }
    if let Some(stem) = t.strip_suffix(':') {
        if stem.ends_with(['?', '!', '.']) {
            return stem.to_string();
        }
        return t.to_string();
    }
    if let Some(stem) = t.strip_suffix([',', ';']) {
        return format!("{stem}:");
    }
    if t.ends_with(['?', '!', '.']) {
        return t.to_string();
    }
    format!("{t}:")
}

pub fn render_bullets(text: &str, category: AppCategory) -> String {
    if category == AppCategory::Code {
        return text.to_string();
    }
    text.lines()
        .map(|line| match line.strip_prefix("- ") {
            Some(rest) => format!("• {rest}"),
            None => line.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finish_makes_lists_consistent() {
        assert_eq!(
            finish("The agenda for tomorrow is\n1) we review the numbers.\n3. hiring.\n\n2. the offsite.\nSee you then."),
            "The agenda for tomorrow is:\n1. We review the numbers\n2. Hiring\n3. The offsite\n\nSee you then."
        );
        assert_eq!(
            finish("We need,\n\n* chairs\n\u{2022} cups"),
            "We need:\n- Chairs\n- Cups"
        );
        // A question or a sentence before the list keeps its own ending.
        assert_eq!(
            finish("Can you review it?:\n- the doc"),
            "Can you review it?\n- The doc"
        );
        // Long items keep their full stops.
        let long = "Steps:\n1. Open the settings page and find the privacy tab. Then wait.\n2. Turn it off.";
        assert_eq!(finish(long), long);
    }

    #[test]
    fn email_keeps_its_blank_lines_through_the_pipeline() {
        use super::super::rules;
        let out = "Hi Priya, hope you're doing well. Let me know.\n\nThanks,\nRahul";
        let shown = layout(
            &rules::punctuate(&rules::tidy(out)),
            AppCategory::Other,
            false,
        );
        assert_eq!(
            shown,
            "Hi Priya,\n\nHope you're doing well. Let me know.\n\nThanks,\nRahul"
        );
    }

    #[test]
    fn plain_marks_drops_invented_exclamations_and_semicolons() {
        assert_eq!(
            plain_marks("thanks for the help", "Thanks for the help!"),
            "Thanks for the help."
        );
        assert_eq!(
            plain_marks(
                "the launch went well we got 300 signups",
                "The launch went well; we got 300 signups."
            ),
            "The launch went well. We got 300 signups."
        );
        // Spoken "exclamation point" / "semicolon" already became marks.
        assert_eq!(plain_marks("wow! great", "Wow! Great."), "Wow! Great.");
        assert_eq!(plain_marks("a; b", "A; b."), "A; b.");
    }

    #[test]
    fn email_shape_needs_a_sign_off() {
        // A chat message with a greeting isn't an email.
        let chat = "Hi Priya, are you coming tonight?";
        assert_eq!(email_shape(chat), chat);
        assert_eq!(
            email_shape("Hello team,\nThe build is green.\nBest regards,\nAmit"),
            "Hello team,\n\nThe build is green.\n\nBest regards,\nAmit"
        );
    }

    #[test]
    fn scannable_splits_long_paragraphs() {
        let text = "The launch went well. We got 300 signups. The main complaint was onboarding. We should cut it. I'll draft a proposal by Friday.";
        assert_eq!(
            short_paragraphs(text),
            "The launch went well. We got 300 signups.\n\nThe main complaint was onboarding. We should cut it.\n\nI'll draft a proposal by Friday."
        );
        // Two sentences, a list item and "3.5 GB" stay as they are.
        assert_eq!(short_paragraphs("It works. Ship it."), "It works. Ship it.");
        assert_eq!(
            short_paragraphs("1. Check. Then go. Now. Ok."),
            "1. Check. Then go. Now. Ok."
        );
        assert_eq!(
            short_paragraphs("We need 3.5 GB. That's all."),
            "We need 3.5 GB. That's all."
        );
    }

    #[test]
    fn finish_leaves_prose_and_emails_alone() {
        let email = "Hi Priya,\n\nHope you're well. The contract is ready.\n\nThanks,\nRahul";
        assert_eq!(finish(email), email);
        assert_eq!(finish("One\n\n\n\nTwo\n"), "One\n\nTwo");
        assert_eq!(finish("In 2024. we grew"), "In 2024. we grew");
    }

    #[test]
    fn prompt_names_the_layout_and_the_names() {
        assert_eq!(
            system_prompt(true, &["Priya".into(), "Voicy".into()]),
            "Format this dictation. mode: scannable\nnames: Priya, Voicy"
        );
        assert_eq!(
            system_prompt(false, &[]),
            "Format this dictation. mode: normal"
        );
    }

    #[test]
    fn bullets_follow_the_app() {
        let list = "Things to buy:\n- Milk\n- Eggs";
        assert_eq!(
            render_bullets(list, AppCategory::Personal),
            "Things to buy:\n• Milk\n• Eggs"
        );
        assert_eq!(render_bullets(list, AppCategory::Code), list);
    }

    #[test]
    fn finds_the_model_with_or_without_a_tag() {
        assert!(installed(&["voicy-format:latest".into()]));
        assert!(installed(&["voicy-format".into()]));
        assert!(!installed(&["qwen3:1.7b".into()]));
    }

    /// The installed `voicy-format` model through the real path: rules,
    /// model, guard, tidy, punctuation, finishing pass. Needs Ollama:
    /// `cargo test --release --lib format_live -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn format_live() {
        use super::super::{gate, rules};
        let cases = [
            (false, "so the agenda for tomorrow is first we review the q3 numbers second we talk about hiring and third we finalize the offsite location"),
            (false, "hey can you send me the deck before 5 thanks"),
            (false, "hi priya hope you're doing well i wanted to check if the contract is ready for review let me know if you need anything from my side thanks rahul"),
            (false, "kal meeting 3 baje hai nahi nahi 4 baje hai please slides ready rakhna"),
            (false, "to set it up one download the app two sign in with your work email and three turn on notifications"),
            (true, "we need chairs plates cups and a speaker for the party"),
            (true, "the launch went well we got 300 signups on day one the main complaint was the onboarding being too long we should cut it to three screens i'll draft a proposal by friday"),
            (false, "see you tomorrow at 5 period thanks for the help comma really appreciate it"),
            (false, "the feedback was bullet point checkout takes too long bullet point the font is small"),
            (false, "he dont like the new design and there is many issues with the colors"),
            (false, "groceries ke liye pehla doodh dusra bread aur teesra anda lena hai"),
            (false, "quick update the client loved the demo but they want the pricing page changed before friday can we sync tomorrow open bracket ideally morning close bracket"),
        ];
        let rt = tokio::runtime::Runtime::new().unwrap();
        for (scannable, raw) in cases {
            let text = rules::run(raw, true, true);
            let rewrite = gate::needs_ai(&text).is_some();
            let t = std::time::Instant::now();
            let out = rt.block_on(run(
                "http://127.0.0.1:11434",
                &text,
                scannable,
                rewrite,
                &[],
            ));
            let ms = t.elapsed().as_millis();
            let shown = match &out {
                Some(o) => layout(
                    &rules::punctuate(&rules::tidy(o)),
                    AppCategory::Other,
                    scannable,
                ),
                None => format!("(guard rejected; cleanup model would run) {text}"),
            };
            println!("IN : {raw}\nOUT ({ms} ms, scannable={scannable}):\n{shown}\n");
        }
    }
}

#[cfg(test)]
mod install_tests {
    use super::*;

    /// Downloads the release, checks it, hands it to the local Ollama and
    /// creates the model, then formats one dictation with it:
    /// cargo test --release --lib install_live -- --ignored --nocapture
    #[test]
    #[ignore]
    fn install_live() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let base = "http://127.0.0.1:11434";
            let dir = std::env::temp_dir().join("voicy-format-install-test");
            std::fs::create_dir_all(&dir).unwrap();
            let path = dir.join("voicy-format.gguf.partial");
            let t = Instant::now();
            download(&path).await.unwrap();
            println!("downloaded and verified in {:?}", t.elapsed());
            let ollama = reqwest::Client::builder().no_proxy().build().unwrap();
            let blob = format!("{base}/api/blobs/sha256:{GGUF_SHA256}");
            upload(&ollama, &blob, &path).await.unwrap();
            std::fs::remove_file(&path).unwrap();
            install(base, &dir).await.unwrap();
            println!("installed in {:?}", t.elapsed());
            let out = run(
                base,
                "so the feedback was first checkout is slow second the font is small",
                false,
                false,
                &[],
            )
            .await
            .unwrap();
            println!("{out}");
            assert!(out.contains("1. "));
        });
    }
}
