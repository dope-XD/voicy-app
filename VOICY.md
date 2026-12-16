# Voicy

Personal, local, unlimited voice dictation for Windows and macOS, in English
and Hindi/Hinglish. Hold a key, talk, and clean text appears wherever your
cursor is. Nothing leaves your computer.

Voicy is a fork of [Handy](https://github.com/cjpais/Handy) (MIT). Voicy's own
code lives mostly in `src-tauri/src/voicy/` and `src/components/voicy/`, so
updates from Handy can still be merged (`git fetch upstream`).

## Setup: there isn't any

Install and open Voicy once. It then:

- starts with your computer, quietly in the tray (turn off in Settings ›
  Advanced › Launch at startup);
- checks your hardware and downloads the speech model that fits it best:
  Qwen3-ASR-1.7B on a GPU with 4 GB+ or a 16 GB+ Apple Silicon Mac,
  Qwen3-ASR-0.6B otherwise. Home shows the progress;
- sets English + Hindi, Hinglish output, and Wispr's shortcuts;
- if Ollama is installed, pulls a small cleanup model (`qwen3:1.7b`).

On a Mac the only clicks are macOS's own Microphone and Accessibility prompts.

## Keys (Wispr Flow defaults, all changeable in Settings)

| Action                           | Windows                             | Mac            |
| -------------------------------- | ----------------------------------- | -------------- |
| Push to talk (hold)              | Ctrl + Win                          | Fn             |
| Tap once                         | keeps recording until you tap again | same           |
| Hands-free                       | Ctrl + Win + Space                  | Fn + Space     |
| Command Mode (select text first) | Ctrl + Win + Alt                    | Fn + Ctrl      |
| Paste last transcript            | Alt + Shift + Z                     | Ctrl + Cmd + V |
| Cancel while recording           | Esc                                 | Esc            |

Mac: set System Settings › Keyboard › "Press 🌐 key to" → **Do Nothing**, and
allow Voicy under Privacy › Accessibility and Input Monitoring.

## What happens to what you say

1. **Speech → text** with Qwen3-ASR-1.7B (best measured accuracy for English
   _and_ Hindi in one model), on your GPU via Vulkan (Windows) or Metal (Mac).
2. **Hindi → Hinglish**: Devanagari becomes "kal meeting hai" style Latin text
   (Settings › Languages › Hindi Script to keep Devanagari).
3. **Rules** (every time, ~1 ms): stutters ("the the"), spoken formatting
   ("new line", "naya para", "comma", "question mark").
4. **Smart cleanup** (only when needed): self-corrections ("at 5, actually 6"),
   spoken lists, long run-ons go to a small local model in Ollama. A guard
   throws away any output that adds words you didn't say.
5. **Your dictionary and snippets**, then the **style of the app** you're in
   (Formal / Casual / Very casual per app type, see the Style page).

**Smart formatting** (Style › Formatting): when Voicy's own `voicy-format`
model is installed in Ollama, it replaces step 4. It is a 0.6B model trained
only to lay out dictation: numbered lists when you count things out ("first…
second…", "one… two…"), emails with the greeting and sign-off on their own
lines, and in the **Scannable** layout short paragraphs and bullets. The same
guard checks it, so it can't add words you didn't say. Voicy installs it by
itself: on launch, if Ollama is running and doesn't have it, Voicy downloads it
once (640 MB) from the
[voicy-format releases](https://github.com/dope-XD/voicy-format/releases),
checks its sha256 and creates the model in Ollama. To ship a retrained model,
publish a new release and bump `VERSION`, `GGUF_URL` and `GGUF_SHA256` in
`voicy/format.rs`. Training scripts and the benchmark live outside this repo
(`voicy-train/`).

## Focus mode (ADHD-friendly)

One switch in the sidebar, with each part separately switchable on the Style
page. Why each choice was made, with sources: [docs/ADHD-DESIGN.md](docs/ADHD-DESIGN.md).

- Home becomes one card per job: the shortcut in big keys, the last
  dictation with Copy always visible, other shortcuts behind a click.
- Calm motion: short fades instead of slides; switches turn green, so the
  ember color only means "recording".
- Fewer settings: rarely changed pages move under More settings.
- No pop-ups for learned words; the pill shows how long you've been talking.
- Dictation uses the Scannable layout.
- Never streaks, badges or reminders.

## It learns

After Voicy types, it reads back only that text field (up to 40 s, never
password fields) and learns from what you change:

- a corrected word ("deepack" → "Deepak") becomes a dictionary entry: names
  right away, other words after you make the same fix twice;
- habits per app (deleting the full stop in WhatsApp → Casual there);
- your edits become examples that make the smart cleanup write like you.

Everything is stored in `voicy.db` in the app data folder
(`%APPDATA%\com.voicy.dictation` on Windows). The Learning page shows it and can
reset it.

## Local AI (Ollama)

Smart cleanup and Command Mode use [Ollama](https://ollama.com). Voicy picks
the best model you have; for cleanup a small one is best:

```
ollama pull qwen3:1.7b
```

Command Mode prefers a bigger model (e.g. `qwen3:8b`). Models stay loaded for
30 minutes after use; for long dictations Voicy warms the cleanup model while
you are still talking. On GPUs under 11 GB Voicy uses the 4B/1.7B models for
grammar, because the 8B and the speech model together don't fit and both slow
down.

## Privacy and security

- Speech, text and learning all stay on the computer. Ollama's address is
  restricted to `localhost`, even if `voicy.json` is edited by hand.
- The learning watcher never reads password fields or password managers.
- The interface runs under a strict Content Security Policy, can only load
  files from Voicy's recordings folder, and has no updater (nothing is
  downloaded except the models above).

## Building

Windows (Git Bash):

```
source scripts/voicy-env.sh      # VS-bundled CMake + Vulkan SDK paths
bun install
bun run tauri build --bundles nsis
```

The installer lands in `src-tauri/target/release/bundle/nsis/`.

Mac: push to GitHub and run the **Voicy macOS build** workflow from the
Actions tab; download the `.dmg` artifact. It's unsigned, so the first time
right-click Voicy.app → Open.

Tests: `cd src-tauri && cargo test --release --lib`. Live checks against
Ollama: `cargo test --release --lib live_ -- --ignored --nocapture`.

Brand assets: `python branding/build.py` regenerates every logo/icon SVG;
`bun tauri icon branding/out/app-icon-macos.svg` rasterizes the app icons.

UI preview without the native app: `bun run dev`, then open
`http://localhost:1420/preview.html?page=Style` (or `?overlay=1&demo=locked`
for the recording pill).
