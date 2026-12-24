//! Local AI via Ollama (http://127.0.0.1:11434). Nothing leaves the machine.
//!
//! Ollama runs the model in its own process and unloads it after `KEEP_ALIVE`
//! of idle time, so Voicy itself stays light. Cleanup asks for greedy output
//! with thinking off and a token cap a little above the input length.

use serde::{Deserialize, Serialize};
use specta::Type;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Small, fast models in order of preference for cleanup.
/// For the best grammar, on GPUs with room for it next to the speech model.
/// On Voicy's grammar benchmark (src/voicy/grammar_eval.rs): qwen3:8b 22/22
/// (~0.3 s), qwen3:4b-instruct 19/22 with its misses still correct English
/// (~0.2 s), qwen3:1.7b 16/22 (~0.1 s).
const BEST_PREFERENCE: &[&str] = &[
    "qwen3:8b",
    "qwen3:4b-instruct",
    "qwen2.5:7b",
    "llama3.1:8b",
    "qwen3:1.7b",
    "qwen2.5:3b",
    "llama3.2:3b",
    "gemma3:4b",
    "qwen2.5:1.5b",
    "mistral:7b",
];

/// The model Voicy fetches for each grammar setting.
pub const BEST_MODEL: &str = "qwen3:8b";
pub const FAST_MODEL: &str = "qwen3:1.7b";

const CLEANUP_PREFERENCE: &[&str] = &[
    "qwen3:1.7b",
    "qwen2.5:3b",
    "llama3.2:3b",
    "gemma3:4b",
    "qwen2.5:1.5b",
    "qwen3:8b",
    "qwen2.5:7b",
    "llama3.1:8b",
    "mistral:7b",
];

/// Command Mode reasons over your instruction, so it prefers a larger model.
const COMMAND_PREFERENCE: &[&str] = &[
    "qwen3:8b",
    "qwen2.5:7b",
    "llama3.1:8b",
    "gemma3:4b",
    "mistral:7b",
    "qwen3:1.7b",
    "llama3.2:3b",
];

/// How long Ollama keeps a model loaded after the last request.
/// Long enough that the next dictation in a working session never waits for
/// a reload; short enough to hand the memory back when you stop.
const KEEP_ALIVE: &str = "30m";

#[derive(Serialize, Deserialize, Debug, Clone, Default, Type)]
pub struct LlmStatus {
    /// Ollama answered.
    pub available: bool,
    /// Installed model names.
    pub models: Vec<String>,
    /// What cleanup will use (None: nothing suitable installed).
    pub cleanup_model: Option<String>,
    /// What Command Mode will use.
    pub command_model: Option<String>,
    /// A small cleanup model to suggest when only big ones are installed.
    pub suggested_model: Option<String>,
    /// Voicy's own formatting model is installed.
    pub format_model: bool,
}

/// The one connection pool to Ollama, so a dictation doesn't open a new
/// connection for every request.
fn client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            // Ollama is on loopback; never route it through a system proxy.
            .no_proxy()
            .tcp_nodelay(true)
            .build()
            .unwrap_or_default()
    })
}

#[derive(Deserialize)]
struct TagsResponse {
    models: Vec<TagModel>,
}
#[derive(Deserialize)]
struct TagModel {
    name: String,
}

pub async fn installed_models(base: &str) -> Option<Vec<String>> {
    let models = fetch_models(base).await;
    if let Ok(mut known) = KNOWN.lock() {
        *known = models
            .clone()
            .map(|models| (base.to_string(), Instant::now(), models));
    }
    models
}

/// The last model list Ollama gave, so a dictation doesn't wait for one.
/// Key down refreshes it; it's forgotten when Ollama stops answering.
static KNOWN: Mutex<Option<(String, Instant, Vec<String>)>> = Mutex::new(None);
const KNOWN_FOR: Duration = Duration::from_secs(600);

/// [`installed_models`], from the last list when it's recent.
pub async fn known_models(base: &str) -> Option<Vec<String>> {
    let known = KNOWN.lock().ok().and_then(|known| {
        known
            .as_ref()
            .filter(|(from, at, _)| from == base && at.elapsed() < KNOWN_FOR)
            .map(|(_, _, models)| models.clone())
    });
    match known {
        Some(models) => Some(models),
        None => installed_models(base).await,
    }
}

async fn fetch_models(base: &str) -> Option<Vec<String>> {
    let resp = client()
        .get(format!("{}/api/tags", base.trim_end_matches('/')))
        .timeout(Duration::from_secs(2))
        .send()
        .await
        .ok()?;
    let tags: TagsResponse = resp.json().await.ok()?;
    Some(tags.models.into_iter().map(|m| m.name).collect())
}

fn pick(installed: &[String], configured: &str, preference: &[&str]) -> Option<String> {
    let has = |name: &str| {
        installed
            .iter()
            .find(|m| m.as_str() == name || m.trim_end_matches(":latest") == name)
            .cloned()
    };
    if !configured.trim().is_empty() {
        if let Some(m) = has(configured.trim()) {
            return Some(m);
        }
    }
    preference.iter().find_map(|p| has(p))
}

fn cleanup_preference(best_grammar: bool) -> &'static [&'static str] {
    if best_grammar {
        BEST_PREFERENCE
    } else {
        CLEANUP_PREFERENCE
    }
}

/// What's installed, and what Voicy will use, for these preferences.
pub async fn status_for(cfg: &super::config::VoicyConfig) -> LlmStatus {
    match installed_models(&cfg.ollama_url).await {
        Some(models) => status_of(cfg, models),
        None => LlmStatus::default(),
    }
}

/// [`status_for`] without asking Ollama again when it answered recently.
pub async fn known_status(cfg: &super::config::VoicyConfig) -> LlmStatus {
    match known_models(&cfg.ollama_url).await {
        Some(models) => status_of(cfg, models),
        None => LlmStatus::default(),
    }
}

fn status_of(cfg: &super::config::VoicyConfig, models: Vec<String>) -> LlmStatus {
    let cleanup_model = pick(
        &models,
        &cfg.cleanup_model,
        cleanup_preference(cfg.best_grammar),
    );
    let command_model = pick(&models, &cfg.command_model, COMMAND_PREFERENCE);
    // Suggest the model this grammar setting wants when it isn't installed.
    let wanted = if cfg.best_grammar {
        BEST_MODEL
    } else {
        FAST_MODEL
    };
    let has_wanted = models
        .iter()
        .any(|m| m == wanted || m.trim_end_matches(":latest") == wanted);
    LlmStatus {
        available: true,
        // An older release was trained on other instructions.
        format_model: super::format::installed(&models)
            && cfg.format_model_version >= super::format::VERSION,
        suggested_model: (!has_wanted && cfg.cleanup_model.is_empty()).then(|| wanted.to_string()),
        models,
        cleanup_model,
        command_model,
    }
}

/// Gets the text model ready the moment the key goes down, so the words don't
/// wait for it when it comes up: Voicy's formatter, or the general cleanup
/// model when the formatter isn't installed.
pub fn prewarm(app: tauri::AppHandle) {
    super::passages::reset();
    tauri::async_runtime::spawn(async move {
        let cfg = super::config::get(&app);
        if !cfg.smart_cleanup {
            return;
        }
        let Some(models) = installed_models(&cfg.ollama_url).await else {
            return;
        };
        let model = if cfg.smart_format
            && super::format::installed(&models)
            && cfg.format_model_version >= super::format::VERSION
        {
            Some(super::format::MODEL.to_string())
        } else {
            // The bigger model takes real memory: only when it will be used.
            tokio::time::sleep(Duration::from_secs(if cfg.polish { 0 } else { 3 })).await;
            still_recording(&app)
                .then(|| {
                    pick(
                        &models,
                        &cfg.cleanup_model,
                        cleanup_preference(cfg.best_grammar),
                    )
                })
                .flatten()
        };
        let Some(model) = model else { return };
        // An empty generate request just loads the model.
        let _ = client()
            .post(format!(
                "{}/api/generate",
                cfg.ollama_url.trim_end_matches('/')
            ))
            .timeout(Duration::from_secs(60))
            .json(&serde_json::json!({ "model": model, "keep_alive": KEEP_ALIVE }))
            .send()
            .await;
    });
}

fn still_recording(app: &tauri::AppHandle) -> bool {
    use tauri::Manager;
    app.try_state::<std::sync::Arc<crate::managers::audio::AudioRecordingManager>>()
        .is_some_and(|rm| rm.is_recording())
}

/// Downloads a model into Ollama (blocking until it's there).
pub async fn pull(base: &str, model: &str, timeout: Duration) -> Result<(), String> {
    let resp = client()
        .post(format!("{}/api/pull", base.trim_end_matches('/')))
        .timeout(timeout)
        .json(&serde_json::json!({ "model": model, "stream": false }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if resp.status().is_success() {
        Ok(())
    } else {
        Err(format!("Ollama returned {}", resp.status()))
    }
}

#[derive(Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<ChatMessage<'a>>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    think: Option<bool>,
    keep_alive: &'a str,
    options: serde_json::Value,
}

#[derive(Deserialize)]
struct ChatResponse {
    message: Option<ChatResponseMessage>,
}
#[derive(Deserialize)]
struct ChatResponseMessage {
    content: String,
}

/// Ollama stopped or the model is gone: ask again next time.
fn forget_models() {
    if let Ok(mut known) = KNOWN.lock() {
        *known = None;
    }
}

/// One chat turn. `examples` are (user, assistant) few-shot pairs.
pub async fn chat(
    base: &str,
    model: &str,
    system: &str,
    examples: &[(String, String)],
    user: &str,
    max_tokens: usize,
    timeout: Duration,
) -> Result<String, String> {
    let mut messages = vec![ChatMessage {
        role: "system",
        content: system,
    }];
    for (u, a) in examples {
        messages.push(ChatMessage {
            role: "user",
            content: u,
        });
        messages.push(ChatMessage {
            role: "assistant",
            content: a,
        });
    }
    messages.push(ChatMessage {
        role: "user",
        content: user,
    });

    let body = ChatRequest {
        model,
        messages,
        stream: false,
        // Qwen3 & co.: reasoning adds seconds and nothing for cleanup.
        // Voicy's formatter was trained without a thinking block, and
        // `think: false` makes Ollama add an empty one to the prompt, so it
        // gets no flag at all.
        think: (!model.starts_with(super::format::MODEL)).then_some(false),
        keep_alive: KEEP_ALIVE,
        options: serde_json::json!({
            "temperature": 0,
            "top_k": 1,
            "num_predict": max_tokens,
        }),
    };
    let url = format!("{}/api/chat", base.trim_end_matches('/'));
    let send = client()
        .post(&url)
        .timeout(timeout)
        .json(&body)
        .send()
        .await;
    let resp = match send {
        Ok(r) => r,
        Err(e) => {
            forget_models();
            return Err(format!("Ollama request failed: {e}"));
        }
    };
    let status = resp.status();
    if !status.is_success() {
        let text = resp.text().await.unwrap_or_default();
        // Older Ollama builds reject `think` for models without reasoning.
        if text.contains("think") {
            return chat_without_think(base, model, system, examples, user, max_tokens, timeout)
                .await;
        }
        forget_models();
        return Err(format!("Ollama returned {status}: {text}"));
    }
    let parsed: ChatResponse = resp.json().await.map_err(|e| e.to_string())?;
    Ok(clean_reply(
        &parsed.message.map(|m| m.content).unwrap_or_default(),
    ))
}

async fn chat_without_think(
    base: &str,
    model: &str,
    system: &str,
    examples: &[(String, String)],
    user: &str,
    max_tokens: usize,
    timeout: Duration,
) -> Result<String, String> {
    let mut messages = vec![serde_json::json!({"role": "system", "content": system})];
    for (u, a) in examples {
        messages.push(serde_json::json!({"role": "user", "content": u}));
        messages.push(serde_json::json!({"role": "assistant", "content": a}));
    }
    messages.push(serde_json::json!({"role": "user", "content": user}));
    let body = serde_json::json!({
        "model": model,
        "messages": messages,
        "stream": false,
        "keep_alive": KEEP_ALIVE,
        "options": {"temperature": 0, "top_k": 1, "num_predict": max_tokens},
    });
    let url = format!("{}/api/chat", base.trim_end_matches('/'));
    let resp = client()
        .post(&url)
        .timeout(timeout)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Ollama request failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Ollama returned {}", resp.status()));
    }
    let parsed: ChatResponse = resp.json().await.map_err(|e| e.to_string())?;
    Ok(clean_reply(
        &parsed.message.map(|m| m.content).unwrap_or_default(),
    ))
}

/// Strips reasoning blocks and wrapping quotes/fences some models add.
pub fn clean_reply(reply: &str) -> String {
    let mut text = reply.to_string();
    while let (Some(start), Some(end)) = (text.find("<think>"), text.find("</think>")) {
        if end < start {
            break;
        }
        text.replace_range(start..end + "</think>".len(), "");
    }
    let mut t = text.trim();
    if t.starts_with("```") {
        t = t.trim_start_matches('`').trim_start_matches("text").trim();
        t = t.trim_end_matches('`').trim();
    }
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        t = &t[1..t.len() - 1];
    }
    t.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_configured_then_preference() {
        let installed = vec!["qwen3:8b".to_string(), "qwen3:1.7b".to_string()];
        assert_eq!(
            pick(&installed, "", BEST_PREFERENCE).as_deref(),
            Some("qwen3:8b")
        );
        assert_eq!(
            pick(&installed, "", CLEANUP_PREFERENCE).as_deref(),
            Some("qwen3:1.7b")
        );
        assert_eq!(
            pick(&installed, "qwen3:8b", CLEANUP_PREFERENCE).as_deref(),
            Some("qwen3:8b")
        );
        assert_eq!(
            pick(&installed, "", COMMAND_PREFERENCE).as_deref(),
            Some("qwen3:8b")
        );
        assert_eq!(pick(&[], "", CLEANUP_PREFERENCE), None);
    }

    #[test]
    fn replies_are_unwrapped() {
        assert_eq!(
            clean_reply("<think>hmm</think>\nLet's meet at 6."),
            "Let's meet at 6."
        );
        assert_eq!(clean_reply("\"Hello there\""), "Hello there");
        assert_eq!(clean_reply("```\nHi\n```"), "Hi");
    }
}
