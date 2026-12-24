#!/usr/bin/env bash
# Every icon file, from the geometry in build.py. Run in Git Bash with a Python
# that has fonttools, brotli and pillow:  PY=python bash branding/icons.sh
set -euo pipefail
cd "$(dirname "$0")/.."
PY="${PY:-python}"
"$PY" branding/build.py
node branding/rasterize.mjs
# macOS keeps a margin around the tile; everything else is nearly full-bleed.
bunx tauri icon branding/out/app-icon-macos.png -o branding/out/macos >/dev/null
bunx tauri icon src-tauri/icons/logo.png -o src-tauri/icons >/dev/null
cp branding/out/macos/icon.icns src-tauri/icons/icon.icns
# Windows shows 16-32 px in the taskbar and title bar: use the small cut there.
"$PY" - <<'PYEOF'
from PIL import Image
big = Image.open("src-tauri/icons/logo.png").convert("RGBA")
small = [Image.open(f"branding/out/small-{px}.png").convert("RGBA") for px in (16, 20, 24, 32)]
rest = [big.resize((px, px), Image.LANCZOS) for px in (48, 64, 128, 256)]
frames = small + rest
frames[-1].save("src-tauri/icons/icon.ico", sizes=[f.size for f in frames], append_images=frames[:-1])
small[-1].save("src-tauri/icons/32x32.png")
# The installer only takes 24-bit BMP.
for name, size in (("side", (164, 314)), ("header", (150, 57))):
    art = Image.open(f"branding/out/installer-{name}.png").convert("RGB")
    art.resize(size, Image.LANCZOS).save(f"src-tauri/nsis/{name}.bmp")
PYEOF
rm -rf branding/out/macos branding/out/*.png
