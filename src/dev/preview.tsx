/**
 * Browser-only UI preview: runs the real Voicy frontend against a mocked
 * backend, so the design can be reviewed without the native app.
 * Open http://localhost:1420/preview.html with `bun run dev`.
 */
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import catalog from "../../packages/voicy-models/catalog.json";
// Your real settings, copied locally (git-ignored); absent in a fresh clone.
const found = import.meta.glob("./preview-settings.json", {
  eager: true,
  import: "default",
});
const settings = (Object.values(found)[0] ?? {
  onboarding_completed: true,
  bindings: {},
}) as Record<string, unknown>;

const params = new URLSearchParams(location.search);
const now = Math.floor(Date.now() / 1000);
const sample = [
  "Kal 3 baje meeting hai, please slides ready rakhna.",
  "Can you send me the final numbers before the review on Friday? I want to double-check the margins.",
  "Theek hai, main shaam ko call karta hoon.",
  "Remind the team that the launch moved to next Tuesday.",
  "Draft looks good. Let's tighten the intro and ship it.",
  "Mujhe lagta hai yeh approach better hai, but let's test it first.",
  "The invoice for March is still open. Could you check whether the client got the second reminder? If they did, I'll call them on Thursday.",
  "Book the dentist for the 14th, any time after four.",
  "Three things for the review:\n\n1. Pricing page copy\n2. The new onboarding\n3. Support hours over the holidays",
];
const entries = params.has("empty")
  ? []
  : sample.map((text, i) => ({
      id: i + 1,
      file_name: `rec-${i}.wav`,
      timestamp: now - [2, 41, 190, 1530, 2990, 4400, 5900, 7300, 8900][i] * 60,
      saved: false,
      title: "",
      transcription_text: text,
      // The third was edited, so its original can be shown.
      post_processed_text:
        i === 1
          ? "Could you send the final numbers before Friday's review? I want to double-check the margins."
          : null,
      post_process_prompt: null,
      post_process_requested: false,
      source_name: null,
      language: "en",
      language_source: null,
    }));

const MB = 1024 * 1024;
// The real catalogue, with a few models already here.
const ON_DISK = ["qwen3-asr-1.7b", "parakeet-unified-en-0.6b"];
const models = catalog.models
  .filter((m) => m.role === "asr")
  .map((m) => {
    const file = (
      m.files as unknown as Record<string, { filename: string; size: number }>
    )[m.quant];
    return {
      id: `${m.repository}/${file.filename}`,
      name: m.name,
      description: m.description,
      filename: file.filename,
      source: {
        HuggingFace: { repo_id: m.repository, revision: m.revision },
      },
      size_mb: Math.round(file.size / MB),
      is_downloaded: ON_DISK.includes(m.id.toLowerCase()),
      is_downloading: false,
      partial_size: 0,
      accuracy_score: 0.8,
      speed_score: 0.8,
      supports_translation: m.capabilities.translate,
      is_recommended: false,
      supported_languages: m.languages,
      supports_language_selection: m.languages.length > 1,
      is_custom: false,
      supports_streaming: m.capabilities.streaming,
      supports_language_detection: m.capabilities.languageDetection,
    };
  });
const voicyConfig = {
  smart_cleanup: true,
  cleanup_model: "",
  command_model: "",
  ollama_url: "http://127.0.0.1:11434",
  polish: true,
  best_grammar: true,
  smart_format: true,
  scannable: false,
  focus_mode: params.has("focus"),
  focus_calm_motion: true,
  focus_short_settings: true,
  whisper_boost: true,
  context_names: true,
  remove_fillers: true,
  voice_commands: true,
  learning: true,
  learn_habits: true,
  styles: {
    personal: "casual",
    work: "formal",
    email: "formal",
    other: "formal",
  },
  edit_levels: {
    personal: "medium",
    work: "high",
    email: "high",
    code: "none",
    other: "high",
  },
  setup_version: 1,
  speed_tuned: true,
  cleanup_model_pulled: false,
  format_model_version: 0,
  voice_focus: true,
  last_version: "",
};
if (params.get("theme")) localStorage.setItem("theme", params.get("theme")!);
(settings as Record<string, unknown>).theme = params.get("theme") ?? "light";
if (params.get("lang"))
  (settings as Record<string, unknown>).app_language = params.get("lang");
if (params.get("onboarding")) {
  (settings as Record<string, unknown>).onboarding_completed = false;
}

(window as any).__TAURI_OS_PLUGIN_INTERNALS__ = {
  platform: "windows",
  os_type: "windows",
  family: "windows",
  version: "10.0.26100",
  arch: "x86_64",
  eol: "\r\n",
  exe_extension: "exe",
};

mockWindows("main");
mockIPC(
  (cmd) => {
    switch (cmd) {
      case "get_app_settings":
      case "get_default_settings":
        return settings;
      case "get_history_entries":
        return { entries, has_more: false };
      case "get_active_notices":
      case "get_retired_models":
      case "get_available_microphones":
      case "get_available_output_devices":
        return [];
      case "get_windows_microphone_permission_status":
        return { supported: false, overall_access: "allowed" };
      case "get_current_model":
        return (settings as any).selected_model ?? "";
      case "get_available_models":
        return models;
      case "get_model_load_status":
        return {
          is_loaded: true,
          current_model: (settings as any).selected_model ?? null,
        };
      case "is_recording":
        return false;
      case "plugin:app|version":
        return "1.2.0";
      case "voicy_get_config":
        return voicyConfig;
      case "voicy_set_config":
        return null;
      case "voicy_llm_status":
        return {
          available: true,
          models: ["qwen3:8b", "qwen2.5:7b", "llama3.1:8b"],
          cleanup_model: "qwen3:8b",
          command_model: "qwen3:8b",
          suggested_model: "qwen3:1.7b",
          format_model: true,
        };
      case "voicy_list_replacements":
        return [
          {
            id: 1,
            heard: "deepack",
            written: "Deepak",
            source: "learned",
            seen: 1,
            active: true,
            hits: 6,
            created: now,
          },
          {
            id: 2,
            heard: "get hub",
            written: "GitHub",
            source: "learned",
            seen: 2,
            active: true,
            hits: 3,
            created: now,
          },
          {
            id: 3,
            heard: "fig ma",
            written: "Figma",
            source: "manual",
            seen: 1,
            active: true,
            hits: 1,
            created: now,
          },
          {
            id: 4,
            heard: "tory",
            written: "Tauri",
            source: "learned",
            seen: 1,
            active: false,
            hits: 0,
            created: now,
          },
        ];
      case "voicy_list_snippets":
        return [
          {
            id: 1,
            trigger: "my calendar link",
            expansion: "https://cal.com/example/30min",
            created: now,
          },
          {
            id: 2,
            trigger: "thanks reply",
            expansion:
              "Thanks for the quick turnaround! I'll review and get back to you by end of day.",
            created: now,
          },
        ];
      case "voicy_learning_stats":
        return {
          dictations: 214,
          words: 6120,
          ai_cleanups: 38,
          rules_only: 176,
          corrections_seen: 19,
          words_learned: 7,
          pending_words: 2,
          snippets: 2,
          apps_with_habits: 3,
        };
      default:
        return null;
    }
  },
  { shouldMockEvents: true },
);

if (params.get("overlay")) {
  // Recording pill: drive it with real events from the console, e.g.
  //   __emit("show-overlay", "recording"); __emit("recording-ready", null)
  const { emit } = await import("@tauri-apps/api/event");
  (window as any).__emit = emit;
  document.body.style.background = params.get("bg") ?? "#e9e9ed";
  await import("../overlay/main");
  // ?demo=recording|locked|command|working drives the pill for screenshots.
  const demo = params.get("demo");
  if (demo) {
    setTimeout(async () => {
      if (demo === "working") {
        await emit("show-overlay", "transcribing");
        return;
      }
      if (demo === "notice") {
        await emit("overlay-notice", {
          id: 1,
          code: "PasteFailed",
          source: "Dictation",
          level: "error",
          detail: null,
          timestamp: now,
        });
        await emit("show-overlay", "notice");
        return;
      }
      await emit("show-overlay", demo === "live" ? "streaming" : "recording");
      if (demo === "arming") return;
      await emit("recording-ready", null);
      if (demo === "live")
        await emit("stream-text-event", {
          committed:
            "Hi Priya, thanks for sending the draft over. I read it on the train and I think the second section",
          tentative: "is the strongest part",
        });
      if (demo === "locked")
        await emit("recording-state-event", { phase: "locked" });
      if (demo === "command") await emit("voicy-command-mode", true);
      let t = 0;
      setInterval(() => {
        t += 0.35;
        emit(
          "mic-level",
          Array.from(
            { length: 16 },
            (_, i) => Math.abs(Math.sin(t + i * 0.8)) * 0.85,
          ),
        );
      }, 50);
    }, 400);
  }
} else {
  await import("../main");
  // ?notice raises one of each level.
  if (params.has("notice")) {
    const { emit } = await import("@tauri-apps/api/event");
    const notices = [
      {
        code: "PasteFailed",
        level: "error",
        source: "dictation",
        detail: null,
      },
      {
        code: "PostProcessFailed",
        level: "warning",
        source: "file",
        detail: "connection refused (127.0.0.1:11434)",
      },
    ];
    setTimeout(
      () => emit("notices-changed", { notices, raised: notices[0] }),
      900,
    );
    if (params.get("notice") === "learned")
      setTimeout(
        () => emit("voicy-learned", { heard: "deepack", written: "Deepak" }),
        1000,
      );
  }
  // ?page=Style opens that page, for screenshots.
  const page = params.get("page");
  const SIDEBAR = [
    "Home",
    "History",
    "Notes",
    "Dictionary",
    "Style",
    "Learning",
    "Settings",
  ];
  if (page) {
    const open = () => {
      // By position: the labels change with ?lang.
      const btn =
        document.querySelectorAll<HTMLElement>("aside nav button")[
          SIDEBAR.indexOf(page)
        ];
      if (btn) btn.click();
      else setTimeout(open, 100);
    };
    setTimeout(open, 300);
  }
}
