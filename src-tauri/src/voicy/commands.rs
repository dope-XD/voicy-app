//! Tauri commands behind Voicy's own screens (Dictionary, Style, Learning).

use tauri::AppHandle;

use super::config::{self, VoicyConfig};
use super::llm::{self, LlmStatus};
use super::store::{self, LearningStats, Replacement, Snippet};

#[tauri::command]
#[specta::specta]
pub fn voicy_get_config(app: AppHandle) -> VoicyConfig {
    config::get(&app)
}

#[tauri::command]
#[specta::specta]
pub fn voicy_set_config(app: AppHandle, config: VoicyConfig) -> Result<(), String> {
    config::update(&app, |cfg| *cfg = cfg.with_choices(config))
}

/// Forget the learned voice; voice focus learns it again from the next
/// few dictations.
#[tauri::command]
#[specta::specta]
pub fn voicy_reset_voice_profile(app: AppHandle) {
    super::voice::reset_profile(&app);
}

#[tauri::command]
#[specta::specta]
pub fn voicy_list_replacements(app: AppHandle) -> Result<Vec<Replacement>, String> {
    store::list_replacements(&app)
}

#[tauri::command]
#[specta::specta]
pub fn voicy_add_replacement(app: AppHandle, heard: String, written: String) -> Result<(), String> {
    if heard.trim().is_empty() || written.trim().is_empty() {
        return Err("Both sides are needed".into());
    }
    if heard.chars().count() > 100 || written.chars().count() > 200 {
        return Err("That's too long for a correction".into());
    }
    store::add_manual_replacement(&app, &heard, &written)
}

#[tauri::command]
#[specta::specta]
pub fn voicy_delete_replacement(app: AppHandle, id: i64) -> Result<(), String> {
    store::delete_replacement(&app, id)
}

#[tauri::command]
#[specta::specta]
pub fn voicy_list_snippets(app: AppHandle) -> Result<Vec<Snippet>, String> {
    store::list_snippets(&app)
}

#[tauri::command]
#[specta::specta]
pub fn voicy_add_snippet(app: AppHandle, trigger: String, expansion: String) -> Result<(), String> {
    if trigger.trim().is_empty() || expansion.is_empty() {
        return Err("Both a trigger and the text are needed".into());
    }
    if trigger.chars().count() > 100 || expansion.chars().count() > 20_000 {
        return Err("That snippet is too long".into());
    }
    store::add_snippet(&app, &trigger, &expansion)
}

#[tauri::command]
#[specta::specta]
pub fn voicy_delete_snippet(app: AppHandle, id: i64) -> Result<(), String> {
    store::delete_snippet(&app, id)
}

#[tauri::command]
#[specta::specta]
pub fn voicy_learning_stats(app: AppHandle) -> LearningStats {
    store::stats(&app)
}

#[tauri::command]
#[specta::specta]
pub fn voicy_reset_learning(app: AppHandle) -> Result<(), String> {
    store::reset_learning(&app)
}

#[tauri::command]
#[specta::specta]
pub async fn voicy_llm_status(app: AppHandle) -> LlmStatus {
    let cfg = config::get(&app);
    llm::status_for(&cfg).await
}
