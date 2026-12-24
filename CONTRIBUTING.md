# Working on Voicy

1. Set up your machine with [BUILD.md](BUILD.md), then `bun install`.
2. Download the voice detection model (see AGENTS.md, "Model Setup").
3. `bun run tauri dev` runs the app. `bun run dev` plus
   `http://localhost:1420/preview.html` shows the interface without it.
4. Before committing:

   ```bash
   bun run lint && bun run build && bun run check:translations && bun run check:names
   cd src-tauri && cargo fmt && cargo test --release --lib
   ```

Architecture, error notices and code style are described in
[AGENTS.md](AGENTS.md). Translations have their own guide:
[CONTRIBUTING_TRANSLATIONS.md](CONTRIBUTING_TRANSLATIONS.md).
