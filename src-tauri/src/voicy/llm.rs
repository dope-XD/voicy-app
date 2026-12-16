//! Local AI via Ollama (http://127.0.0.1:11434). Nothing leaves the machine.
//!
//! Ollama runs the model in its own process and unloads it after `KEEP_ALIVE`
//! of idle time, so Voicy itself stays light. Cleanup asks for greedy output
//! with thinking off and a token cap a little above the input length.

use serde::{Deserialize, Serialize};
use specta::Type;
use std::time::Duration;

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

fn client(timeout: Duration) -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(timeout)
        // Ollama is on loopback; never route it through a system proxy.
        .no_proxy()
        .build()
        .unwrap_or_default()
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
    let resp = client(Duration::from_secs(2))
        .get(format!("{}/api/tags", base.trim_end_matches('/')))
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
    let Some(models) = installed_models(&cfg.ollama_url).await else {
        return LlmStatus::default();
    };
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
        format_model: super::format::installed(&models),
        suggested_model: (!has_wanted && cfg.cleanup_model.is_empty()).then(|| wanted.to_string()),
        models,
        cleanup_model,
        command_model,
    }
}

/// Starts loading the cleanup model in Ollama while you're still talking.
/// With polish on, every dictation uses it, so it's warmed right away; with
/// polish off only long takes (which may need cleanup) warm it.
pub fn prewarm_if_long(app: tauri::AppHandle) {
    use tauri::Manager;
    tauri::async_runtime::spawn(async move {
        let after = if super::config::get(&app).polish {
            Duration::from_millis(300)
        } else {
            Duration::from_secs(3)
        };
        tokio::time::sleep(after).await;
        let recording = app
            .try_state::<std::sync::Arc<crate::managers::audio::AudioRecordingManager>>()
            .is_some_and(|rm| rm.is_recording());
        let cfg = super::config::get(&app);
        if !recording || !cfg.smart_cleanup {
            return;
        }
        let Some(models) = installed_models(&cfg.ollama_url).await else {
            return;
        };
        let Some(model) = pick(
            &models,
            &cfg.cleanup_model,
            cleanup_preference(cfg.best_grammar),
        ) else {
            return;
        };
        // An empty generate request just loads the model.
        let _ = client(Duration::from_secs(60))
            .post(format!(
                "{}/api/generate",
                cfg.ollama_url.trim_end_matches('/')
            ))
            .json(&serde_json::json!({ "model": model, "keep_alive": KEEP_ALIVE }))
            .send()
            .await;
    });
}

/// Downloads a model into Ollama (blocking until it's there).
pub async fn pull(base: &str, model: &str, timeout: Duration) -> Result<(), String> {
    let resp = client(timeout)
        .post(format!("{}/api/pull", base.trim_end_matches('/')))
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
        think: (model != super::format::MODEL).then_some(false),
        keep_alive: KEEP_ALIVE,
        options: serde_json::json!({
            "temperature": 0,
            "top_k": 1,
            "num_predict": max_tokens,
        }),
    };
    let url = format!("{}/api/chat", base.trim_end_matches('/'));
    let send = client(timeout).post(&url).json(&body).send().await;
    let resp = match send {
        Ok(r) => r,
        Err(e) => return Err(format!("Ollama request failed: {e}")),
    };
    let status = resp.status();
    if !status.is_success() {
        let text = resp.text().await.unwrap_or_default();
        // Older Ollama builds reject `think` for models without reasoning.
        if text.contains("think") {
            return chat_without_think(base, model, system, examples, user, max_tokens, timeout)
                .await;
        }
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
    let resp = client(timeout)
        .post(&url)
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
