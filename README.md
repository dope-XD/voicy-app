# Voicy

Personal, local, unlimited voice dictation for Windows and macOS, in English
and Hindi/Hinglish. Hold a key, talk, and clean text appears wherever your
cursor is. Nothing leaves your computer.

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
4. **Edit level** (per app type, on the Style page): Voicy's own small model
   edits the text as much as you asked for, and the meaning check compares the
   result with what you said.
5. **Your dictionary and snippets**, then the **style of the app** you're in
   (Formal / Casual / Very casual per app type, see the Style page).

### Edit levels

| Level  | What Voicy does                                                          | Default for             |
| ------ | ------------------------------------------------------------------------ | ----------------------- |
| None   | types what you said                                                      | code editors, terminals |
| Light  | removes fillers, fixes grammar, applies self-corrections, lays out lists |                         |
| Medium | also cuts repetition and tightens clumsy sentences                       | personal chats          |
| High   | also rewrites into concise, polished text                                | email, work, other      |

History keeps your original words, with one click to get them back.

**Meaning check** (`voicy/guard.rs`): names, numbers, dates, "not", limits such
as "probably" or "only", and who does what must survive the edit, and nothing
may be added. If an edit fails, Voicy tries again at Light, and if that fails
too it uses the rules-only text from step 3.

**The formatter** is `voicy-format`, a small model trained only to edit
dictation, so it never answers what you dictate. Voicy installs it by itself:
on launch, if Ollama is running and doesn't have it, Voicy downloads it once
from the [voicy-format releases](https://github.com/dope-XD/voicy-format/releases),
checks its sha256 and creates the model in Ollama. To ship a retrained model,
publish a new release and bump `VERSION`, `GGUF_URL` and `GGUF_SHA256` in
`voicy/format.rs`. Training scripts and the test sets live outside this repo
(`voicy-train/`).

## Focus mode (ADHD-friendly)

One switch in the sidebar, with each part separately switchable on the Style
page. Why each choice was made, with sources: [docs/ADHD-DESIGN.md](docs/ADHD-DESIGN.md).

- Home becomes one card per job: the shortcut in big keys, the last
  dictation with Copy always visible, other shortcuts behind a click.
- Calm motion: short fades instead of slides; switches turn green, so the
  orange only means "recording".
- Fewer settings: rarely changed ones move under More settings.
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
  files from Voicy's recordings folder, and downloads only the
  models above and signed Voicy updates.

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

## Reference

### CLI Parameters

Voicy supports command-line flags for controlling a running instance and customizing startup behavior. These work on all platforms (macOS, Windows, Linux). Largely this is a beta feature.

**Remote control flags** (sent to an already-running instance via the single-instance plugin; if Voicy isn't running, the toggle flags start it and begin recording):

```bash
voicy --toggle-transcription    # Toggle recording on/off
voicy --toggle-post-process     # Toggle recording with post-processing on/off
voicy --cancel                  # Cancel the current operation
```

**Startup flags:**

```bash
voicy --start-hidden            # Start without showing the main window
voicy --no-tray                 # Start without the system tray icon
voicy --debug                   # Enable debug mode with verbose logging
voicy --help                    # Show all available flags
```

Flags can be combined for autostart scenarios:

```bash
voicy --start-hidden --no-tray
```

> **macOS tip:** When Voicy is installed as an app bundle, invoke the binary directly:
>
> ```bash
> /Applications/Voicy.app/Contents/MacOS/Voicy --toggle-transcription
> ```

### Transcription hook

Advanced users on macOS and Linux can rewrite text right before Voicy pastes it. Put an executable at `hooks/transcription` in Voicy's app data folder (`~/Library/Application Support/com.voicy.dictation/` on macOS, `~/.local/share/com.voicy.dictation/` on Linux). Voicy writes the text to its stdin, after any LLM post-processing, and pastes its stdout. One trailing newline is removed, and empty output pastes nothing. If the hook fails or runs longer than 30 seconds, the original text is pasted.

The hook doesn't get your shell's `PATH`: on macOS, Voicy started from the Dock or Finder only sees `/usr/bin:/bin:/usr/sbin:/sbin`. Use absolute paths for anything else, such as `/opt/homebrew/bin/opencc`.

Example that prefixes `#` when Terminal is the frontmost app (macOS):

```bash
mkdir -p ~/Library/Application\ Support/com.voicy.dictation/hooks
cd ~/Library/Application\ Support/com.voicy.dictation/hooks
cat > transcription << 'EOF'
#!/bin/bash
app=$(osascript -e 'tell application "System Events" to get name of first application process whose frontmost is true')
if [ "$app" = "Terminal" ]; then echo "# $(cat)"; else cat; fi
EOF
chmod +x transcription
```

### Bluetooth Headset Microphones (macOS)

Using a Bluetooth headset microphone on macOS may temporarily reduce playback quality or volume while recording because Bluetooth switches to bidirectional audio. Keep your headphones as the output device and select your Mac's built-in or an external microphone in Voicy to avoid this.

### fn and Globe Key Shortcuts (macOS)

Shortcuts that include the `fn` (Globe) key **only work on Apple keyboards** — your Mac's built-in keyboard or an Apple external keyboard. They will never trigger on a third-party keyboard, even while it is connected to the same Mac.

This is a hardware limitation rather than a Voicy bug. `fn` is not part of the standard USB HID keyboard specification: Apple reports it through a vendor-specific usage that macOS honors only from Apple devices, while third-party keyboards handle their `Fn` key entirely in firmware and send nothing to the computer. There is no event for Voicy to listen for.

If you switch between a MacBook keyboard and an external one, pick a shortcut built from standard modifiers (`ctrl`, `option`, `shift`, `command`) or a regular key instead.

### Administrator Apps (Windows)

Windows doesn't let Voicy paste into apps that are running as administrator, so Voicy shows an error and the transcript is saved in History. With the Voicy Keys keyboard implementation, the shortcut also won't work while an administrator app is focused. This is expected. To use Voicy with these apps, run Voicy as administrator too.

### Linux

**Paste Method:**

On Linux, new installs paste with **Shift+Insert** (**Clipboard (Shift+Insert)** in **Advanced → Paste Method**). It puts the transcript on both the clipboard and the primary selection, so the same key pastes in GUI apps (which read the clipboard) and in terminals such as kitty, Ghostty, Alacritty and GNOME Terminal (which read the primary selection), then restores both. **Direct** typing is still available, but it depends on your keyboard layout: it can drop capitals and accented characters or type the wrong characters on non-US layouts.

**Text Input Tools:**

Voicy needs a tool to send the paste key (or to type, with Direct). Install the appropriate one for your display server:

| Display Server | Recommended Tool | Install Command                                    |
| -------------- | ---------------- | -------------------------------------------------- |
| X11            | `xdotool`        | `sudo apt install xdotool`                         |
| Wayland        | `wtype`          | `sudo apt install wtype`                           |
| Both           | `dotool`         | `sudo apt install dotool` (requires `input` group) |

- **X11**: Install `xdotool` for both direct typing and clipboard paste shortcuts
- **Ubuntu 26.04**: Has Wayland display server by default. `wtype` does not work, you need to install `ydotool` and configure systemd as described.
- **Wayland**: Install `wtype` (preferred) or `dotool` for text input to work correctly
- **dotool setup**: Requires adding your user to the `input` group: `sudo usermod -aG input $USER` (then log out and back in)

Without these tools, Voicy falls back to enigo which may have limited compatibility, especially on Wayland.

**Wayland Support (Linux):**

- Limited support for Wayland display server
- Requires [`wtype`](https://github.com/atx/wtype) or [`dotool`](https://sr.ht/~geb/dotool/) for text input to work correctly (see [Linux Notes](#linux) below for installation)

**Other Notes:**

- **Runtime library dependency (`libgtk-layer-shell.so.0`)**:
  - Voicy links `gtk-layer-shell` on Linux. If startup fails with `error while loading shared libraries: libgtk-layer-shell.so.0`, install the runtime package for your distro:

    | Distro        | Package to install    | Example command                        |
    | ------------- | --------------------- | -------------------------------------- |
    | Ubuntu/Debian | `libgtk-layer-shell0` | `sudo apt install libgtk-layer-shell0` |
    | Fedora/RHEL   | `gtk-layer-shell`     | `sudo dnf install gtk-layer-shell`     |
    | Arch Linux    | `gtk-layer-shell`     | `sudo pacman -S gtk-layer-shell`       |

  - For building from source on Ubuntu/Debian, you may also need `libgtk-layer-shell-dev`.

- The recording overlay is disabled by default on Linux (`Overlay Position: None`) because certain compositors treat it as the active window. When the overlay is visible it can steal focus, which prevents Voicy from pasting back into the application that triggered transcription. If you enable the overlay anyway, be aware that clipboard-based pasting might fail or end up in the wrong window.
- Voicy picks the WebKit renderer on Linux from the linked WebKitGTK version: 2.54 and newer keep the compositor on shared memory (`WEBKIT_DMABUF_RENDERER_FORCE_SHM=1`), older releases disable DMA-BUF rendering (`WEBKIT_DISABLE_DMABUF_RENDERER=1`). Explicit values for either variable are preserved. For rendering workarounds, see [Troubleshooting → Configure the WebKit renderer](#3-configure-the-webkit-renderer).
- If Voicy fails to start reliably on Linux, see [Troubleshooting → Linux Startup Crashes or Instability](#linux-startup-crashes-or-instability).
- **Global keyboard shortcuts (Wayland):** On Wayland, system-level shortcuts must be configured through your desktop environment or window manager. Use the [CLI flags](#cli-parameters) as the command for your custom shortcut.

  **GNOME:**
  1. Open **Settings > Keyboard > Keyboard Shortcuts > Custom Shortcuts**
  2. Click the **+** button to add a new shortcut
  3. Set the **Name** to `Toggle Voicy Transcription`
  4. Set the **Command** to `voicy --toggle-transcription`
  5. Click **Set Shortcut** and press your desired key combination (e.g., `Super+O`)

  **KDE Plasma:**
  1. Open **System Settings > Shortcuts > Custom Shortcuts**
  2. Click **Edit > New > Global Shortcut > Command/URL**
  3. Name it `Toggle Voicy Transcription`
  4. In the **Trigger** tab, set your desired key combination
  5. In the **Action** tab, set the command to `voicy --toggle-transcription`

  **Sway / i3:**

  Add to your config file (`~/.config/sway/config` or `~/.config/i3/config`):

  ```ini
  bindsym $mod+o exec voicy --toggle-transcription
  ```

  **Hyprland:**

  Add to your config file (`~/.config/hypr/hyprland.conf`):

  ```ini
  bind = $mainMod, O, exec, voicy --toggle-transcription
  ```

- You can also trigger Voicy externally via Unix signals or the CLI flags, which lets Wayland window managers or other hotkey daemons keep ownership of keybindings:

  | Action                                    | Trigger                                                  |
  | ----------------------------------------- | -------------------------------------------------------- |
  | Toggle transcription                      | `pkill -USR2 -n voicy` or `voicy --toggle-transcription` |
  | Toggle transcription with post-processing | `voicy --toggle-post-process`                            |

  Example Sway config:

  ```ini
  bindsym $mod+o exec pkill -USR2 -n voicy
  bindsym $mod+p exec voicy --toggle-post-process
  ```

  `pkill` here simply delivers the signal—it does not terminate the process.

  > **Behavior change:** older releases also accepted `SIGUSR1` for toggling transcription with post-processing. WebKitGTK — the webview engine embedded in Voicy on Linux — uses SIGUSR1 internally to coordinate JavaScript garbage collection, so listening for it caused phantom recordings and interrupted dictations every few minutes. Voicy no longer listens for SIGUSR1 on Linux; the post-processing toggle is still available via `voicy --toggle-post-process`. **Remove any `pkill -USR1` bindings**: the signal is now delivered straight to WebKit's internal handler and can crash the app.

**Overlay & Pasting Issues (Linux):**

- The recording overlay window can interfere with pasting transcribed text into target applications on Linux (X11)
- **Solution:** Open **Settings > Advanced** and set **"Overlay Position"** to **"None"** to disable the overlay
- Enable **"Audio Feedback"** (also in Advanced) if you still want audible confirmation of recording state
- Users who upgrade from older versions or import settings from other platforms may need to manually apply this change

## Troubleshooting

### Previous Clipboard Content Is Pasted Instead of the Transcription

If the transcription is correct in **History** but Voicy inserts text you copied earlier,. With the standard clipboard paste method, Voicy restores your previous clipboard after a fixed delay. Under load, the receiving application may read the clipboard only after that restoration.

1. Open Voicy's settings window and press `Cmd+Shift+D` (macOS) or `Ctrl+Shift+D` (Windows/Linux) to reveal **Debug**.
2. On **macOS and Windows**, try **Reliable Paste (Beta)** in Debug with a clipboard paste method selected. It uses clipboard read notifications to delay restoration instead of relying on the standard fixed delay. Test it in the application where the problem occurs; it is still experimental.
3. If Reliable Paste is disabled or unavailable, increase **Paste Delay (After)** in Debug and test again. This controls the wait before restoring your previous clipboard. **Paste Delay (Before)** controls the wait before sending the paste keystroke and addresses a different part of the operation. These delay settings apply to the standard paste path, not Reliable Paste.

If the problem persists, add your Voicy version, operating system, receiving application, paste method, Reliable Paste setting, and before/after delays to the existing issue. Redact private dictated text before sharing logs.

### Manual Model Installation (For Proxy Users or Network Restrictions)

If you're behind a proxy, firewall, or in a restricted network environment where Voicy cannot download models automatically, you can manually download and install them. The URLs are publicly accessible from any browser.

#### Step 1: Find Your App Data Directory

1. Open Voicy settings
2. Navigate to the **About** section
3. Copy the "App Data Directory" path shown there, or use the shortcuts:
   - **macOS**: `Cmd+Shift+D` to open debug menu
   - **Windows/Linux**: `Ctrl+Shift+D` to open debug menu

The typical paths are:

- **macOS**: `~/Library/Application Support/com.voicy.dictation/`
- **Windows**: `C:\Users\{username}\AppData\Roaming\com.voicy.dictation\`
- **Linux**: `~/.config/com.voicy.dictation/`

#### Step 2: Create Models Directory

Inside your app data directory, create a `models` folder if it doesn't already exist:

```bash
# macOS/Linux
mkdir -p ~/Library/Application\ Support/com.voicy.dictation/models

# Windows (PowerShell)
New-Item -ItemType Directory -Force -Path "$env:APPDATA\com.voicy.dictation\models"
```

#### Step 3: Download Model Files

Download the models you want from below

**Whisper Models (single .bin files):**

- Small (487 MB): `https://blob.handy.computer/ggml-small.bin`
- Medium (492 MB): `https://blob.handy.computer/whisper-medium-q4_1.bin`
- Turbo (1600 MB): `https://blob.handy.computer/ggml-large-v3-turbo.bin`
- Large (1100 MB): `https://blob.handy.computer/ggml-large-v3-q5_0.bin`

**Parakeet Unified EN 0.6B (single `.gguf` file, recommended):**

- Q8_0 (731 MB): `https://huggingface.co/handy-computer/parakeet-unified-en-0.6b-gguf/resolve/main/parakeet-unified-en-0.6b-Q8_0.gguf`

#### Step 4: Install Models

**For Whisper Models (.bin files):**

Simply place the `.bin` file directly into the `models` directory:

```
{app_data_dir}/models/
├── ggml-small.bin
├── whisper-medium-q4_1.bin
├── ggml-large-v3-turbo.bin
└── ggml-large-v3-q5_0.bin
```

**For GGUF Models (.gguf files):**

Place the `.gguf` file directly into the `models` directory, exactly like the Whisper `.bin` files above. Voicy also picks up models already present in the shared Hugging Face cache (`~/.cache/huggingface/hub`), so a copy downloaded by another tool works without being moved.

**Important Notes:**

- Do not rename the `.bin` or `.gguf` files—use the exact filenames from the download URLs
- After placing the files, restart Voicy to detect the new models

#### Step 5: Verify Installation

1. Restart Voicy
2. Open Settings → Models
3. Your manually installed models should now appear as "Downloaded"
4. Select the model you want to use and test transcription

### Custom Whisper Models

Voicy can auto-discover custom Whisper GGML models placed in the `models` directory. This is useful for users who want to use fine-tuned or community models not included in the default model list.

**How to use:**

1. Obtain a Whisper model in GGML `.bin` format (e.g., from [Hugging Face](https://huggingface.co/models?search=whisper%20ggml))
2. Place the `.bin` file in your `models` directory (see paths above)
3. Restart Voicy to discover the new model
4. The model will appear in the "Custom Models" section of the Models settings page

**Important:**

- Community models are user-provided and may not receive troubleshooting assistance
- The model must be a valid Whisper GGML format (`.bin` file)
- Model name is derived from the filename (e.g., `my-custom-model.bin` → "My Custom Model")

### Linux Startup Crashes or Instability

If Voicy fails to start reliably on Linux — for example, it crashes shortly after launch, never shows its window, or reports a Wayland protocol error — try the steps below in order.

**1. Install (or reinstall) `gtk-layer-shell`**

Voicy uses `gtk-layer-shell` for its recording overlay and links against it at runtime. A missing or broken installation is the most common cause of startup failures and can manifest as a crash or a hang well before any window is shown. Make sure the runtime package is installed for your distro:

| Distro        | Package to install    | Example command                        |
| ------------- | --------------------- | -------------------------------------- |
| Ubuntu/Debian | `libgtk-layer-shell0` | `sudo apt install libgtk-layer-shell0` |
| Fedora/RHEL   | `gtk-layer-shell`     | `sudo dnf install gtk-layer-shell`     |
| Arch Linux    | `gtk-layer-shell`     | `sudo pacman -S gtk-layer-shell`       |

If it is already installed and you still see startup problems, try reinstalling it (e.g. `sudo pacman -S gtk-layer-shell` again) in case the library files were corrupted by a partial upgrade.

**2. Disable the GTK layer shell overlay (`VOICY_NO_GTK_LAYER_SHELL`)**

If installing the library does not help, you can skip `gtk-layer-shell` initialization entirely as a workaround. On some compositors (notably KDE Plasma under Wayland) it has been reported to interact poorly with the recording overlay. With this variable set, the overlay falls back to a regular always-on-top window:

```bash
VOICY_NO_GTK_LAYER_SHELL=1 voicy
```

**3. Configure the WebKit renderer (`WEBKIT_DISABLE_DMABUF_RENDERER` / `WEBKIT_DMABUF_RENDERER_FORCE_SHM`)**

Voicy picks the renderer at startup from the WebKitGTK build it links, because the DMA-BUF renderer crashes on some GPU/driver combinations but the non-composited fallback loses pixels on the 2.54 series:

- **WebKitGTK 2.54 and newer:** the compositor stays enabled and is forced onto shared memory with `WEBKIT_DMABUF_RENDERER_FORCE_SHM=1`. 2.54 composites only the damaged region of every frame, so the previous workaround (`WEBKIT_DISABLE_DMABUF_RENDERER=1`) left transparent windows — such as the recording overlay — showing only their animated parts.
- **Older releases:** DMA-BUF rendering is disabled with `WEBKIT_DISABLE_DMABUF_RENDERER=1`, which can cause blank windows but matches the previous behavior.

Explicit environment-variable values are preserved, including in the Nix package:

```bash
# Force the legacy non-composited renderer (2.54: partial frames may reappear)
WEBKIT_DISABLE_DMABUF_RENDERER=1 voicy

# Keep the compositor on shared memory (the 2.54 default below)
WEBKIT_DMABUF_RENDERER_FORCE_SHM=1 voicy

# Let WebKit use DMA-BUF when supported (may reintroduce the GPU/driver crashes)
WEBKIT_DISABLE_DMABUF_RENDERER=0 voicy
```

Fully quit Voicy, including its tray instance, before testing a value. Running a second instance with `--toggle-transcription` does not change the running process's environment.

**Making a workaround permanent**

Set the variable in the environment of the launcher that actually starts Voicy. Shell profile exports may not apply to desktop-menu or autostart launches. If you launch Voicy from a `.desktop` file, you can prefix the `Exec=` line, e.g.:

```ini
Exec=env VOICY_NO_GTK_LAYER_SHELL=1 voicy
```

Voicy's built-in autostart rewrites its generated desktop entry, so editing that entry is not a durable workaround. For autostart, use an appropriate session/service environment, or disable Voicy's built-in autostart and manage your own startup entry with the required variable.

If a workaround helps you, please describing your distro, desktop environment, and session type — that information helps us narrow down the underlying bug.

### Empty recording overlay on Hyprland / Omarchy

If the recording overlay is empty or bordered, fully quit Voicy and launch a
[native installation](BUILD.md#linux-install-from-source) with Wayland enabled:

```bash
env -u VOICY_NO_GTK_LAYER_SHELL GDK_BACKEND=wayland voicy
```

If this works, apply `GDK_BACKEND=wayland` only to Voicy's launcher.

The AppImage forces `GDK_BACKEND=x11` in its launch script, after your environment, so
`GDK_BACKEND=wayland ./Voicy.AppImage` has no effect. Use `VOICY_GDK_BACKEND` instead; Voicy copies it
into `GDK_BACKEND` before GTK starts:

```bash
VOICY_GDK_BACKEND=wayland ./Voicy_x.y.z_amd64.AppImage
```

For a launcher, put the variable in the `.desktop` entry, for example
`Exec=env VOICY_GDK_BACKEND=wayland /path/to/Voicy_x.y.z_amd64.AppImage`.

Try native Wayland if the AppImage shows a frozen Language dropdown, a black window after closing
to the tray and relaunching, or exits with
`Failed to initialize gtk backend` on a Wayland-only compositor such as Niri without XWayland. The AppImage defaults to X11 because of
[tauri#8541](https://github.com/tauri-apps/tauri/issues/8541), so this stays opt-in.

### Vulkan Overlays and Capture Tools on Windows (`VOICY_KEEP_VULKAN_IMPLICIT_LAYERS`)

On Windows, Voicy asks the Vulkan loader to skip implicit layers to avoid crashes caused by overlay and capture hooks. GPU acceleration remains enabled; this does not change system-wide settings.

To opt out for GPU selection or debugging tools, fully quit Voicy (including the tray icon), then run both commands in the same PowerShell window:

```powershell
$env:VOICY_KEEP_VULKAN_IMPLICIT_LAYERS = "1"
& "$env:ProgramFiles\Voicy\voicy.exe"
```

Adjust the executable path if needed. This override only applies to apps launched from that PowerShell session, not the Start menu. Voicy also preserves any existing `VK_LOADER_LAYERS_DISABLE` value.

### Shortcuts stopped working on macOS

A password field, Terminal's "Secure Keyboard Entry" or a stuck login window
can turn on Secure Input, which hides key presses from every other app. Close
the app Voicy names in its warning, turn off Terminal › Secure Keyboard Entry,
or lock and unlock the screen.

## License

MIT, see [LICENSE](LICENSE). Bundled packages keep their own notices in their
folders under `src-tauri/crates/` and `packages/`.
