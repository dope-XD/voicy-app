//! Voicy's own preferences, kept apart from Voicy's settings store so the two
//! evolve independently. Saved as `voicy.json` in the app data folder.

use serde::{Deserialize, Serialize};
use specta::Type;
use std::sync::{Mutex, OnceLock};
use tauri::AppHandle;

/// How a category of apps wants text to look (Wispr's "Styles").
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    /// Full capitalization and punctuation.
    Formal,
    /// Capitalized, but no full stop at the very end (chat-style).
    Casual,
    /// Lowercase sentence starts and no final full stop.
    VeryCasual,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Type)]
pub struct Styles {
    /// WhatsApp, Telegram, Messenger, Discord, Signal...
    pub personal: Tone,
    /// Slack, Teams, Google Chat...
    pub work: Tone,
    /// Outlook, Gmail, Mail, Thunderbird...
    pub email: Tone,
    /// Everything else (documents, browsers, notes).
    pub other: Tone,
}

impl Default for Styles {
    fn default() -> Self {
        Self {
            personal: Tone::Casual,
            work: Tone::Formal,
            email: Tone::Formal,
            other: Tone::Formal,
        }
    }
}

/// How much Voicy may change what you said.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum EditLevel {
    /// Types what you said.
    None,
    /// Fillers, grammar, punctuation, self-corrections and lists.
    Light,
    /// Also cuts repetition and tightens clumsy sentences.
    Medium,
    /// Also rewrites into concise, polished text.
    High,
}

/// The edit level for each kind of app.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct EditLevels {
    pub personal: EditLevel,
    pub work: EditLevel,
    pub email: EditLevel,
    pub code: EditLevel,
    pub other: EditLevel,
}

impl Default for EditLevels {
    fn default() -> Self {
        Self {
            personal: EditLevel::Medium,
            work: EditLevel::High,
            email: EditLevel::High,
            code: EditLevel::None,
            other: EditLevel::High,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct VoicyConfig {
    /// Run the local AI cleanup when the text needs it (self-corrections,
    /// lists, long run-ons). Off = rules only.
    pub smart_cleanup: bool,
    /// Ollama model for cleanup; empty picks the best small one installed.
    pub cleanup_model: String,
    /// Ollama model for Command Mode; empty picks the best one installed.
    pub command_model: String,
    /// Where Ollama listens.
    pub ollama_url: String,
    /// Fix punctuation and grammar on every dictation (not only when it
    /// needs a rewrite).
    pub polish: bool,
    /// Lay out dictation with Voicy's own formatting model: paragraphs,
    /// bullet and numbered lists, email layout.
    pub smart_format: bool,
    /// The scannable layout (short paragraphs, bullets for lists of things).
    pub scannable: bool,
    /// Focus mode, Voicy's ADHD-friendly mode (see docs/ADHD-DESIGN.md).
    pub focus_mode: bool,
    /// In Focus mode: fades instead of movement.
    pub focus_calm_motion: bool,
    /// In Focus mode: only the settings people change; the rest behind
    /// "More settings".
    pub focus_short_settings: bool,
    /// Best grammar (an 8B model, ~0.3 s) instead of fastest (1.7B, ~0.1 s).
    pub best_grammar: bool,
    /// Amplify quiet speech (whispering, a distant mic) before recognition.
    pub whisper_boost: bool,
    /// Use names visible on screen (chat title, the text you're replying to)
    /// as hints, so names are spelled right. Read only at the moment you
    /// start dictating, kept in memory, never stored.
    pub context_names: bool,
    /// Remove "um", "uh", "matlab", repeated words...
    pub remove_fillers: bool,
    /// "new line", "new paragraph", "comma", "full stop"...
    pub voice_commands: bool,
    /// Learn from corrections you make after Voicy types.
    pub learning: bool,
    /// Adapt Casual/Very casual per app from your own edits.
    pub learn_habits: bool,
    pub styles: Styles,
    /// How much Voicy may reword, per kind of app.
    pub edit_levels: EditLevels,
    /// Which one-time setup step has run (see `setup.rs`).
    pub setup_version: u32,
    /// The grammar model and model-unload time were matched to this
    /// machine's GPU memory (done once, also for existing installs).
    pub speed_tuned: bool,
    /// Whether auto setup already tried pulling a cleanup model into Ollama.
    pub cleanup_model_pulled: bool,
    /// Which release of Voicy's formatting model is installed in Ollama
    /// (0 = none yet). A newer `format::VERSION` is fetched on launch.
    pub format_model_version: u32,
    /// Cut other people's speech out of dictations, using a voice profile
    /// learned from your own dictations (see `voice.rs`).
    pub voice_focus: bool,
    /// The version Voicy last ran as, to announce an update after it lands.
    pub last_version: String,
}

impl Default for VoicyConfig {
    fn default() -> Self {
        Self {
            smart_cleanup: true,
            cleanup_model: String::new(),
            command_model: String::new(),
            ollama_url: "http://127.0.0.1:11434".to_string(),
            polish: true,
            best_grammar: true,
            smart_format: true,
            scannable: false,
            focus_mode: false,
            focus_calm_motion: true,
            focus_short_settings: true,
            whisper_boost: true,
            context_names: true,
            remove_fillers: true,
            voice_commands: true,
            learning: true,
            learn_habits: true,
            styles: Styles::default(),
            edit_levels: EditLevels::default(),
            setup_version: 0,
            speed_tuned: false,
            cleanup_model_pulled: false,
            format_model_version: 0,
            voice_focus: true,
            last_version: String::new(),
        }
    }
}

/// Read on the audio thread at the start of each recording, so kept as an
/// atomic instead of locking the config.
static WHISPER_BOOST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub fn whisper_boost() -> bool {
    WHISPER_BOOST.load(std::sync::atomic::Ordering::Relaxed)
}

fn publish(cfg: &VoicyConfig) {
    WHISPER_BOOST.store(cfg.whisper_boost, std::sync::atomic::Ordering::Relaxed);
}

fn cache() -> &'static Mutex<Option<VoicyConfig>> {
    static CACHE: OnceLock<Mutex<Option<VoicyConfig>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

fn path(app: &AppHandle) -> Option<std::path::PathBuf> {
    crate::portable::app_data_dir(app)
        .ok()
        .map(|dir| dir.join("voicy.json"))
}

pub fn get(app: &AppHandle) -> VoicyConfig {
    read(app, &mut cache().lock().unwrap_or_else(|e| e.into_inner()))
}

fn read(app: &AppHandle, cached: &mut Option<VoicyConfig>) -> VoicyConfig {
    if let Some(cfg) = cached.as_ref() {
        return cfg.clone();
    }
    let mut cfg = path(app)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str::<VoicyConfig>(&s).ok())
        .unwrap_or_default();
    // A hand-edited voicy.json can't point dictation at another machine.
    match validate_ollama_url(&cfg.ollama_url) {
        Ok(url) => cfg.ollama_url = url,
        Err(_) => cfg.ollama_url = VoicyConfig::default().ollama_url,
    }
    publish(&cfg);
    *cached = Some(cfg.clone());
    cfg
}

/// Ollama must be on this computer: dictation never leaves the machine.
pub fn validate_ollama_url(url: &str) -> Result<String, String> {
    let parsed = reqwest::Url::parse(url.trim()).map_err(|_| "Not a valid address".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("Ollama's address must start with http://".into());
    }
    let host = parsed.host_str().unwrap_or_default();
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let local = host.eq_ignore_ascii_case("localhost")
        || host
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback());
    if !local {
        return Err("Ollama must run on this computer (localhost)".into());
    }
    Ok(parsed.as_str().trim_end_matches('/').to_string())
}

/// Changes the config in one step, so two changes made at the same time
/// both last.
pub fn update(app: &AppHandle, change: impl FnOnce(&mut VoicyConfig)) -> Result<(), String> {
    let mut cached = cache().lock().unwrap_or_else(|e| e.into_inner());
    let mut cfg = read(app, &mut cached);
    change(&mut cfg);
    cfg.ollama_url = validate_ollama_url(&cfg.ollama_url)?;
    if let Some(p) = path(app) {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let json = serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
        std::fs::write(&p, json).map_err(|e| format!("Couldn't save voicy.json: {e}"))?;
    }
    publish(&cfg);
    *cached = Some(cfg);
    Ok(())
}

impl VoicyConfig {
    /// What the settings window saves: its copy, except for what Voicy keeps
    /// track of itself. That copy is as old as the window, so saving it whole
    /// undid setup steps that ran since.
    pub fn with_choices(&self, window: VoicyConfig) -> VoicyConfig {
        VoicyConfig {
            setup_version: self.setup_version,
            speed_tuned: self.speed_tuned,
            cleanup_model_pulled: self.cleanup_model_pulled,
            format_model_version: self.format_model_version,
            last_version: self.last_version.clone(),
            ..window
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{validate_ollama_url, VoicyConfig};

    #[test]
    fn a_stale_window_keeps_setup_progress() {
        let window = VoicyConfig {
            format_model_version: 5,
            last_version: "1.1.6".into(),
            scannable: true,
            ..Default::default()
        };
        let now = VoicyConfig {
            setup_version: 1,
            speed_tuned: true,
            cleanup_model_pulled: true,
            format_model_version: 6,
            last_version: "1.2.0".into(),
            ..Default::default()
        };
        let want = VoicyConfig {
            scannable: true,
            ..now.clone()
        };
        assert_eq!(now.with_choices(window), want);
    }

    #[test]
    fn ollama_must_be_local() {
        assert_eq!(
            validate_ollama_url("http://127.0.0.1:11434/").unwrap(),
            "http://127.0.0.1:11434"
        );
        assert!(validate_ollama_url("http://localhost:11434").is_ok());
        assert!(validate_ollama_url("http://[::1]:11434").is_ok());
        assert!(validate_ollama_url("http://example.com:11434").is_err());
        assert!(validate_ollama_url("http://192.168.1.5:11434").is_err());
        assert!(validate_ollama_url("file:///etc/passwd").is_err());
    }
}
