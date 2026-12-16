//! "Paste last transcript" (Wispr: Alt+Shift+Z on Windows, Ctrl+Cmd+V on Mac).

use std::sync::Arc;
use std::time::Duration;

use log::{error, info, warn};
use tauri::{AppHandle, Manager};

use crate::actions::ShortcutAction;
use crate::managers::history::HistoryManager;
use crate::notices::{self, Notice, NoticeCode, NoticeSource};
use crate::utils::{self, PasteOutcome};

pub struct PasteLastAction;

impl ShortcutAction for PasteLastAction {
    fn start(&self, app: &AppHandle, _binding_id: &str, _shortcut_str: &str) {
        let app = app.clone();
        // Off the shortcut thread: we wait for the keys to come up, and
        // paste sleeps between steps.
        let spawned = std::thread::Builder::new()
            .name("paste-last".into())
            .spawn(move || paste_last(&app));
        if let Err(e) = spawned {
            error!("Failed to spawn paste-last thread: {e}");
        }
    }

    fn stop(&self, _app: &AppHandle, _binding_id: &str, _shortcut_str: &str) {}
}

fn paste_last(app: &AppHandle) {
    let history = app.state::<Arc<HistoryManager>>();
    let entry = match history.get_latest_completed_entry() {
        Ok(Some(entry)) => entry,
        Ok(None) => {
            info!("Paste last: no transcript yet");
            return;
        }
        Err(e) => {
            error!("Paste last: failed to read history: {e}");
            return;
        }
    };
    let text = crate::tray::last_transcript_text(&entry).to_string();
    if text.trim().is_empty() {
        return;
    }

    if !crate::voicy::keys::wait_for_modifiers_released(Duration::from_millis(1500)) {
        warn!("Paste last: modifiers still held after 1.5s, pasting anyway");
    }

    match utils::paste(text, app.clone()) {
        Ok(PasteOutcome::Pasted) => info!("Paste last: pasted"),
        Ok(PasteOutcome::Blocked) => notices::raise(
            app,
            Notice::new(NoticeCode::PasteBlockedElevated, NoticeSource::Dictation),
        ),
        Err(e) => {
            error!("Paste last failed: {e}");
            notices::raise(
                app,
                Notice::new(NoticeCode::PasteFailed, NoticeSource::Dictation),
            );
        }
    }
}
