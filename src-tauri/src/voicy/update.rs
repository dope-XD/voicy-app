//! Auto-update from Voicy's own GitHub releases (dope-XD/voicy-app).
//!
//! Shortly after launch and then every few hours, Voicy asks the release feed
//! (`latest.json`, see `plugins.updater` in tauri.conf.json) for a newer
//! version. A newer one is downloaded in the background and checked against
//! the update signing key, then installed once you haven't dictated for a
//! minute, so an update never lands in the middle of a dictation. Voicy then
//! restarts on the new version (on Windows the installer relaunches it).
//!
//! Turned off by the "check for updates" setting or `HANDY_DISABLE_UPDATER`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use log::{debug, info, warn};
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::UpdaterExt;

use crate::managers::audio::AudioRecordingManager;

/// Let startup (speech model, Ollama) settle before the first check.
const FIRST_CHECK: Duration = Duration::from_secs(90);
const EVERY: Duration = Duration::from_secs(4 * 60 * 60);
/// How long Voicy must be idle before it restarts into the new version.
const IDLE_POLL: Duration = Duration::from_secs(15);
const IDLE_POLLS: u32 = 4;

/// One check at a time (the timer and the tray item can overlap).
static CHECKING: AtomicBool = AtomicBool::new(false);

/// Checks now and then on a timer, for as long as Voicy runs.
pub fn start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK).await;
        loop {
            check(&app).await;
            tokio::time::sleep(EVERY).await;
        }
    });
}

/// The tray's "Check for updates".
pub fn check_now(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move { check(&app).await });
}

async fn check(app: &AppHandle) {
    let settings = crate::settings::get_settings(app);
    if !crate::settings::update_checks_effectively_enabled(&settings) {
        return;
    }
    if CHECKING.swap(true, Ordering::SeqCst) {
        return;
    }
    if let Err(e) = update(app).await {
        warn!("Update check failed: {e}");
    }
    CHECKING.store(false, Ordering::SeqCst);
}

async fn update(app: &AppHandle) -> Result<(), String> {
    let updater = app.updater().map_err(|e| e.to_string())?;
    let Some(update) = updater.check().await.map_err(|e| e.to_string())? else {
        debug!("Voicy is up to date");
        return Ok(());
    };
    info!(
        "Voicy {} is available (running {}); downloading",
        update.version, update.current_version
    );
    // The plugin verifies the signature against the public key in
    // tauri.conf.json; a tampered download fails here.
    let bytes = update
        .download(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())?;
    wait_until_idle(app).await;
    info!("Installing Voicy {}", update.version);
    update.install(bytes).map_err(|e| e.to_string())?;
    // macOS: the new app is in place. Windows normally doesn't get here: the
    // installer closes Voicy and starts the new version itself.
    app.restart();
}

/// Returns once nobody has been dictating for `IDLE_POLLS` polls in a row.
async fn wait_until_idle(app: &AppHandle) {
    let mut quiet = 0;
    while quiet < IDLE_POLLS {
        tokio::time::sleep(IDLE_POLL).await;
        let recording = app
            .try_state::<Arc<AudioRecordingManager>>()
            .is_some_and(|rm| rm.is_recording());
        quiet = if recording { 0 } else { quiet + 1 };
    }
}
