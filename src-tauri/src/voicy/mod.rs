//! Voicy-specific additions on top of Voicy.
//!
//! Kept in one module so upstream Voicy changes merge with as few conflicts
//! as possible: Voicy files only get small hooks that call in here.

pub mod command;
pub mod commands;
pub mod config;
pub mod context;
pub mod fetch;
pub mod format;
pub mod gate;
#[cfg(test)]
mod golden;
pub mod grammar;
#[cfg(test)]
mod grammar_eval;
pub mod guard;
pub mod hinglish;
pub mod keys;
pub mod learn;
pub mod llm;
pub mod names;
pub mod passages;
pub mod paste_last;
pub mod pipeline;
pub mod rules;
pub mod setup;
pub mod store;
pub mod update;
pub mod voice;

/// Stops a hands-free recording and pastes it (the Flow bar's stop button).
/// A no-op unless a locked recording is running.
#[tauri::command]
#[specta::specta]
pub fn voicy_stop_hands_free(app: tauri::AppHandle) {
    use tauri::Manager;
    if let Some(coordinator) = app.try_state::<crate::TranscriptionCoordinator>() {
        coordinator.send_hands_free("flow-bar");
    }
}

/// Voicy's app id changed from `com.voicy.app` (a name macOS mistakes for an
/// app bundle) to `com.voicy.dictation`. Moves settings, history, recordings,
/// Voicy's database and the webview's storage (Notes) into the new folders,
/// once, before anything opens them. Entries already in the new folder win.
pub fn migrate_from_old_app_id(app: &tauri::AppHandle) {
    use tauri::Manager;
    // The log file has a new name since 1.2; keep the last old one under it.
    if let Ok(dir) = app.path().app_log_dir() {
        let old = dir.join("handy.log");
        if old.exists() {
            let _ = std::fs::rename(&old, dir.join("voicy-before-1.2.log"));
        }
    }
    const OLD_ID: &str = "com.voicy.app";
    if crate::portable::data_dir().is_some() {
        return;
    }
    let dirs = [app.path().app_data_dir(), app.path().app_local_data_dir()];
    for new_dir in dirs.into_iter().flatten() {
        let Some(old_dir) = new_dir.parent().map(|p| p.join(OLD_ID)) else {
            continue;
        };
        if old_dir == new_dir || !old_dir.is_dir() {
            continue;
        }
        let _ = std::fs::create_dir_all(&new_dir);
        let Ok(entries) = std::fs::read_dir(&old_dir) else {
            continue;
        };
        let mut moved = 0;
        for entry in entries.flatten() {
            let target = new_dir.join(entry.file_name());
            if !target.exists() {
                match std::fs::rename(entry.path(), &target) {
                    Ok(()) => moved += 1,
                    Err(e) => log::warn!(
                        "Couldn't move {:?} to the new data folder: {e}",
                        entry.path()
                    ),
                }
            }
        }
        // Removed only if everything moved.
        let _ = std::fs::remove_dir(&old_dir);
        if moved > 0 {
            log::info!("Moved {moved} items of Voicy data from {old_dir:?} to {new_dir:?}");
        }
    }
}
