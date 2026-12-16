//! Zero-setup first run: Voicy configures itself so there is nothing to do.
//!
//! On launch it (once) turns on start-at-login, sets English + Hindi, and
//! skips the setup screens; then, in the background, it checks the hardware,
//! picks the best speech model the machine can run comfortably, downloads it
//! and makes it active, and fetches a small cleanup model for Ollama if Ollama
//! is installed. Only the OS permission prompts (macOS) still need a click.

use log::{info, warn};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

use super::{config, llm};
use crate::managers::model::ModelManager;
use crate::managers::transcription::TranscriptionManager;

/// Bump to re-run the one-time settings step for everyone.
const SETUP_VERSION: u32 = 1;

/// Most accurate for English and Hindi; wants a real GPU or Apple Silicon.
const ACCURATE_MODEL: &str = "Qwen3-ASR-1.7B-Q8_0.gguf";
/// Same family, a third the size: fast on CPUs and small GPUs.
const LIGHT_MODEL: &str = "Qwen3-ASR-0.6B-Q8_0.gguf";

/// Which speech model fits this machine.
pub(crate) fn choose_model(best_gpu: Option<(bool, u64)>) -> &'static str {
    match best_gpu {
        // A discrete GPU with room for the model plus the desktop.
        Some((true, mb)) if mb >= 4_000 => ACCURATE_MODEL,
        // Apple Silicon reports its GPU as integrated with a working set of
        // about two thirds of RAM: ≥ 6 GB means a 16 GB+ Mac.
        Some((false, mb)) if cfg!(target_os = "macos") && mb >= 6_000 => ACCURATE_MODEL,
        _ => LIGHT_MODEL,
    }
}

/// The one-time settings step. Runs synchronously at startup, before the
/// window decides what to show, so a fresh install opens straight to Home.
pub fn prepare(app: &AppHandle) {
    let mut cfg = config::get(app);
    if cfg.setup_version >= SETUP_VERSION {
        return;
    }
    let mut settings = crate::settings::get_settings(app);
    settings.autostart_enabled = true;
    for code in ["en", "hi"] {
        if !settings.spoken_languages.iter().any(|l| l == code) {
            settings.spoken_languages.push(code.to_string());
        }
    }
    // The model is chosen and fetched automatically below, so the setup
    // screens are skipped; macOS permission prompts still appear.
    settings.onboarding_completed = true;
    crate::settings::write_settings(app, settings);
    crate::autostart::apply_autostart(app, true);

    cfg.setup_version = SETUP_VERSION;
    if let Err(e) = config::set(app, cfg) {
        warn!("Couldn't save setup state: {e}");
    }
    info!("Voicy first-run settings applied (start at login, English + Hindi)");
}

/// Downloads and activates the right speech model if none is ready, and
/// fetches a small cleanup model for Ollama. Runs in the background.
pub fn ensure_models(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        if let Err(e) = ensure_speech_model(&app).await {
            warn!("Automatic speech model setup failed: {e}");
            let _ = app.emit("voicy-setup", SetupEvent::failed(&e));
        }
        ensure_cleanup_model(&app).await;
        ensure_format_model(&app).await;
        ensure_voice_model(&app).await;
    });
}

/// Downloads the speaker model voice focus uses (~30 MB, once). Retried on
/// the next launch if it fails; until then dictation works without it.
async fn ensure_voice_model(app: &AppHandle) {
    let Some(path) = super::voice::model_path(app) else {
        return;
    };
    if path.exists() {
        return;
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let partial = path.with_extension("partial");
    match super::fetch::download(
        super::voice::MODEL_URL,
        super::voice::MODEL_SHA256,
        &partial,
    )
    .await
    {
        Ok(()) => match std::fs::rename(&partial, &path) {
            Ok(()) => info!("Auto setup: voice focus model is ready"),
            Err(e) => warn!("Auto setup: couldn't save the voice model: {e}"),
        },
        Err(e) => {
            warn!("Auto setup: couldn't download the voice model (will retry next launch): {e}")
        }
    }
}

/// Puts Voicy's formatting model into Ollama, or replaces an older release
/// of it. Skipped while Ollama isn't running; retried on the next launch if
/// the download or install fails.
async fn ensure_format_model(app: &AppHandle) {
    let cfg = config::get(app);
    if cfg.format_model_version >= super::format::VERSION {
        return;
    }
    if llm::installed_models(&cfg.ollama_url).await.is_none() {
        return;
    }
    let Ok(dir) = app.path().app_cache_dir() else {
        return;
    };
    let _ = std::fs::create_dir_all(&dir);
    info!("Auto setup: installing Voicy's formatting model into Ollama");
    match super::format::install(&cfg.ollama_url, &dir).await {
        Ok(()) => {
            info!("Auto setup: formatting model is ready");
            let mut cfg = config::get(app);
            cfg.format_model_version = super::format::VERSION;
            let _ = config::set(app, cfg);
        }
        Err(e) => {
            warn!("Auto setup: couldn't install the formatting model (will retry next launch): {e}")
        }
    }
}

#[derive(serde::Serialize, Clone)]
struct SetupEvent {
    stage: &'static str,
    model: Option<String>,
    error: Option<String>,
}

impl SetupEvent {
    fn failed(e: &str) -> Self {
        Self {
            stage: "failed",
            model: None,
            error: Some(e.to_string()),
        }
    }
}

async fn ensure_speech_model(app: &AppHandle) -> Result<(), String> {
    let mm = app.state::<Arc<ModelManager>>().inner().clone();
    let selected = crate::settings::get_settings(app).selected_model;
    if !selected.is_empty()
        && mm
            .get_model_info(&selected)
            .is_some_and(|m| m.is_downloaded)
    {
        return Ok(()); // You already have a working model; keep your choice.
    }

    // The engine lists GPUs once its first worker has probed them.
    let tm = app.state::<Arc<TranscriptionManager>>().inner().clone();
    let best_gpu = tauri::async_runtime::spawn_blocking(move || {
        crate::managers::transcription::voicy_best_gpu(&tm)
    })
    .await
    .map_err(|e| e.to_string())?;
    let file = choose_model(best_gpu);
    info!("Auto setup: best GPU {best_gpu:?} → {file}");

    let model = mm
        .get_available_models()
        .into_iter()
        .find(|m| m.filename == file || m.id.ends_with(file))
        .ok_or_else(|| format!("{file} is not in the model catalog"))?;

    if !model.is_downloaded {
        let _ = app.emit(
            "voicy-setup",
            SetupEvent {
                stage: "downloading",
                model: Some(model.name.clone()),
                error: None,
            },
        );
        mm.download_model(&model.id)
            .await
            .map_err(|e| e.to_string())?;
    }

    let id = model.id.clone();
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::commands::models::switch_active_model(&handle, &id)
    })
    .await
    .map_err(|e| e.to_string())??;
    let _ = app.emit(
        "voicy-setup",
        SetupEvent {
            stage: "ready",
            model: Some(model.name),
            error: None,
        },
    );
    Ok(())
}

/// If Ollama is running but only has large models (or none), pull a small,
/// fast one for cleanup. Tried once; you can always add models yourself.
/// Whether this machine can hold a larger grammar model next to the speech
/// model with room to spare. Measured on an 8 GB RTX 5070: speech model
/// ~3.3 GB, desktop ~0.9 GB, qwen3:8b ~5.6 GB. Together that's over 8 GB,
/// and once Windows starts paging GPU memory both models run 5x slower. So
/// this needs a discrete GPU with 11 GB+, or Apple Silicon with a 14 GB+ GPU
/// working set (about 24 GB of RAM).
pub(crate) fn can_run_best_grammar(best_gpu: Option<(bool, u64)>) -> bool {
    match best_gpu {
        Some((true, mb)) => mb >= 11_000,
        Some((false, mb)) => cfg!(target_os = "macos") && mb >= 14_000,
        None => false,
    }
}

/// Once per install: match the grammar model and the speech model's idle
/// unload to this machine. Earlier versions defaulted to the 8B model and a
/// 5-minute unload, which made dictation slow on 8 GB GPUs.
async fn tune_for_speed(app: &AppHandle) {
    let mut cfg = config::get(app);
    if cfg.speed_tuned {
        return;
    }
    let tm = app.state::<Arc<TranscriptionManager>>().inner().clone();
    let best_gpu = tauri::async_runtime::spawn_blocking(move || {
        crate::managers::transcription::voicy_best_gpu(&tm)
    })
    .await
    .ok()
    .flatten();
    if cfg.best_grammar && !can_run_best_grammar(best_gpu) {
        info!("Auto setup: {best_gpu:?} gets the fast grammar model");
        cfg.best_grammar = false;
    }
    cfg.speed_tuned = true;
    let _ = config::set(app, cfg);

    let mut settings = crate::settings::get_settings(app);
    if settings.model_unload_timeout == crate::settings::ModelUnloadTimeout::Min5 {
        settings.model_unload_timeout = crate::settings::ModelUnloadTimeout::Hour1;
        crate::settings::write_settings(app, settings);
    }
}

async fn ensure_cleanup_model(app: &AppHandle) {
    tune_for_speed(app).await;
    let cfg = config::get(app);
    if cfg.cleanup_model_pulled {
        return;
    }
    let status = llm::status_for(&cfg).await;
    let Some(model) = status.suggested_model.filter(|_| status.available) else {
        return; // Ollama isn't installed, or a small model is already there.
    };
    info!("Auto setup: pulling {model} into Ollama for smart cleanup");
    match llm::pull(&cfg.ollama_url, &model, Duration::from_secs(60 * 60)).await {
        Ok(()) => {
            info!("Auto setup: {model} is ready for smart cleanup");
            // Marked only once it's really there: an interrupted pull (Voicy
            // quit, network dropped) resumes on the next launch.
            let mut cfg = config::get(app);
            cfg.cleanup_model_pulled = true;
            let _ = config::set(app, cfg);
        }
        Err(e) => warn!("Auto setup: couldn't pull {model} (will retry next launch): {e}"),
    }
}

/// True when Voicy was most likely started by the OS at login, so it should
/// stay in the tray. Windows/Linux pass `--start-hidden` from the autostart
/// entry; macOS login items can't carry arguments, so there it's a launch
/// within a few minutes of boot after setup has already run once.
pub fn launched_at_login(app: &AppHandle) -> bool {
    #[cfg(target_os = "macos")]
    {
        let set_up = config::get(app).setup_version >= SETUP_VERSION;
        return set_up && macos_uptime().is_some_and(|up| up < Duration::from_secs(5 * 60));
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
        false
    }
}

#[cfg(target_os = "macos")]
fn macos_uptime() -> Option<Duration> {
    let mut boot = libc::timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    let mut size = std::mem::size_of::<libc::timeval>();
    let name = std::ffi::CString::new("kern.boottime").ok()?;
    let rc = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            &mut boot as *mut _ as *mut libc::c_void,
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc != 0 {
        return None;
    }
    let booted = std::time::UNIX_EPOCH + Duration::from_secs(boot.tv_sec as u64);
    std::time::SystemTime::now().duration_since(booted).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grammar_model_by_hardware() {
        assert!(!can_run_best_grammar(Some((true, 8_151)))); // RTX 5070 Laptop
        assert!(can_run_best_grammar(Some((true, 12_288))));
        assert!(!can_run_best_grammar(Some((true, 4_096))));
        assert!(!can_run_best_grammar(None));
    }

    #[test]
    fn picks_by_hardware() {
        assert_eq!(choose_model(Some((true, 8_151))), ACCURATE_MODEL); // RTX 5070 Laptop
        assert_eq!(choose_model(Some((true, 2_048))), LIGHT_MODEL); // small dGPU
        assert_eq!(choose_model(None), LIGHT_MODEL); // CPU only
        #[cfg(not(target_os = "macos"))]
        assert_eq!(choose_model(Some((false, 16_000))), LIGHT_MODEL); // PC iGPU, shared RAM
    }
}
