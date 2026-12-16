//! Command Mode (Wispr: hold Fn+Ctrl / Ctrl+Win+Alt): select text, speak an
//! instruction ("make this more formal", "translate to Hindi", "bullet
//! points"), and the selection is replaced with the result. With nothing
//! selected, the instruction is answered and the answer is typed.

use log::{info, warn};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tauri_plugin_clipboard_manager::ClipboardExt;

use super::{config, llm};

/// Set while the current recording is a Command Mode recording.
static COMMAND_SESSION: AtomicBool = AtomicBool::new(false);

pub const COMMAND_BINDING: &str = "command_mode";
const COMMAND_TIMEOUT: Duration = Duration::from_secs(45);

/// Command Mode was pressed: the recording that is running (or about to
/// start) is an instruction, not dictation.
pub fn mark(app: &AppHandle) {
    COMMAND_SESSION.store(true, Ordering::SeqCst);
    let _ = app.emit("voicy-command-mode", true);
}

/// A new recording started: it's dictation unless Command Mode marks it.
pub fn reset() {
    COMMAND_SESSION.store(false, Ordering::SeqCst);
}

pub fn take() -> bool {
    COMMAND_SESSION.swap(false, Ordering::SeqCst)
}

/// Copies whatever is selected in the focused app and puts the clipboard back.
fn copy_selection(app: &AppHandle) -> Option<String> {
    let _ = super::keys::wait_for_modifiers_released(Duration::from_millis(1500));
    let clipboard = app.clipboard();
    let saved = clipboard.read_text().ok();
    // A sentinel tells "nothing selected" apart from "same text selected".
    let sentinel = "\u{2063}voicy-empty\u{2063}";
    let _ = clipboard.write_text(sentinel);

    let sent = crate::clipboard::with_enigo(app, |enigo| {
        use enigo::{Direction, Key, Keyboard};
        #[cfg(target_os = "macos")]
        let (modifier, c_key) = (Key::Meta, Key::Other(8)); // kVK_ANSI_C
        #[cfg(target_os = "windows")]
        let (modifier, c_key) = (Key::Control, Key::Other(0x43)); // VK_C
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let (modifier, c_key) = (Key::Control, Key::Unicode('c'));
        enigo
            .key(modifier, Direction::Press)
            .map_err(|e| e.to_string())?;
        enigo
            .key(c_key, Direction::Click)
            .map_err(|e| e.to_string())?;
        std::thread::sleep(Duration::from_millis(30));
        enigo
            .key(modifier, Direction::Release)
            .map_err(|e| e.to_string())?;
        Ok(())
    });
    if let Err(e) = sent {
        warn!("Command Mode: couldn't send copy: {e}");
    }

    let deadline = Instant::now() + Duration::from_millis(450);
    let mut selection = None;
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(30));
        if let Ok(text) = clipboard.read_text() {
            if text != sentinel {
                selection = Some(text).filter(|t| !t.trim().is_empty());
                break;
            }
        }
    }
    match saved {
        Some(text) => {
            let _ = clipboard.write_text(text);
        }
        None => {
            let _ = clipboard.clear();
        }
    }
    selection
}

const EDIT_SYSTEM: &str = "You are a writing assistant built into a dictation app. The user \
selected some text and spoke an instruction about it. Apply the instruction to the selected text \
and output only the resulting text: no preamble, no quotes, no explanation. Keep the original \
language unless asked to translate. Keep formatting (lists, line breaks) unless asked to change it. When asked to change tone or style, rewrite the whole text fully in that tone (for formal: proper greeting-free sentences, full words, correct capitalization).";

const WRITE_SYSTEM: &str = "You are a writing assistant built into a dictation app. The user \
spoke an instruction with no text selected. Do what they ask and output only the text to insert \
at their cursor: no preamble, no quotes, no explanation. Be concise.";

/// One worked example so "formal" means a real rewrite, not a light touch.
fn edit_examples() -> Vec<(String, String)> {
    vec![(
        "Instruction: make this more formal

Selected text:
yo can u check this real quick, kinda urgent"
            .into(),
        "Could you please review this at your earliest convenience? It is somewhat urgent.".into(),
    )]
}

/// Runs the instruction. Returns the text to type (which replaces the
/// selection, since it's still selected), or None to fall back to dictation.
pub async fn run(app: &AppHandle, instruction: &str) -> Option<String> {
    let cfg = config::get(app);
    let status = llm::status_for(&cfg).await;
    let Some(model) = status.command_model else {
        warn!("Command Mode needs a local model in Ollama; none found");
        return None;
    };

    let app_for_copy = app.clone();
    let selection = tauri::async_runtime::spawn_blocking(move || copy_selection(&app_for_copy))
        .await
        .ok()
        .flatten();

    let (system, user) = match &selection {
        Some(sel) => (
            EDIT_SYSTEM,
            format!("Instruction: {instruction}\n\nSelected text:\n{sel}"),
        ),
        None => (WRITE_SYSTEM, format!("Instruction: {instruction}")),
    };
    let max_tokens = selection
        .as_ref()
        .map(|s| s.split_whitespace().count() * 3 + 200)
        .unwrap_or(600)
        .min(2048);
    info!(
        "Command Mode with {model} ({})",
        if selection.is_some() {
            "editing selection"
        } else {
            "writing"
        }
    );
    let examples = if selection.is_some() {
        edit_examples()
    } else {
        Vec::new()
    };
    match llm::chat(
        &cfg.ollama_url,
        &model,
        system,
        &examples,
        &user,
        max_tokens,
        COMMAND_TIMEOUT,
    )
    .await
    {
        Ok(out) if !out.trim().is_empty() => Some(
            // Markdown-style "two spaces" line breaks become plain lines.
            out.lines().map(str::trim_end).collect::<Vec<_>>().join(
                "
",
            ),
        ),
        Ok(_) => None,
        Err(e) => {
            warn!("Command Mode failed: {e}");
            None
        }
    }
}

#[cfg(test)]
mod live_tests {
    //! `cargo test --release --lib live_command -- --ignored --nocapture`
    use super::*;

    #[test]
    #[ignore]
    fn live_command() {
        let model = std::env::var("VOICY_TEST_MODEL").unwrap_or_else(|_| "qwen3:8b".into());
        let cases = [
            (EDIT_SYSTEM, "Instruction: make this more formal\n\nSelected text:\nhey can u send me the numbers asap, need them for the call"),
            (EDIT_SYSTEM, "Instruction: translate to Hindi in Latin letters\n\nSelected text:\nI'll reach the office by ten tomorrow."),
            (EDIT_SYSTEM, "Instruction: turn this into bullet points\n\nSelected text:\nWe need to finalize the budget, hire two engineers and book the venue for the launch."),
            (WRITE_SYSTEM, "Instruction: write a short polite reply declining the meeting on Friday"),
        ];
        tauri::async_runtime::block_on(async {
            for (system, user) in cases {
                let started = Instant::now();
                let examples = if system == EDIT_SYSTEM {
                    edit_examples()
                } else {
                    Vec::new()
                };
                let out = llm::chat(
                    "http://127.0.0.1:11434",
                    &model,
                    system,
                    &examples,
                    user,
                    400,
                    Duration::from_secs(60),
                )
                .await
                .unwrap_or_else(|e| format!("ERROR {e}"));
                println!("\n[{:?}]\n{user}\n--> {out}", started.elapsed());
            }
        });
    }
}
