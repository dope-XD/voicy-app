// Draws branding/out/*.svg to PNG with the installed Chrome: the 64 px tray
// images, and the 1024 px sources for `bun tauri icon`.
//   node branding/rasterize.mjs
import { readFileSync } from "node:fs";
import { chromium } from "playwright-core";

const out = new URL("./out/", import.meta.url);
const resources = new URL("../src-tauri/resources/", import.meta.url);
const icons = new URL("../src-tauri/icons/", import.meta.url);

const browser = await chromium.launch({ channel: "chrome" });
const page = await browser.newPage();
async function draw(svg, px, target) {
  await page.setViewportSize({ width: px, height: px });
  const source = readFileSync(new URL(`${svg}.svg`, out), "utf8");
  await page.setContent(
    `<style>*{margin:0}svg{width:${px}px;height:${px}px;display:block}</style>${source}`,
  );
  const path = decodeURIComponent(target.pathname).replace(/^\/(\w:)/, "$1");
  await page.screenshot({ path, omitBackground: true });
}

for (const name of [
  "tray_idle",
  "tray_recording",
  "tray_transcribing",
  "tray_idle_warning",
  "tray_idle_dark",
  "tray_recording_dark",
  "tray_transcribing_dark",
  "tray_idle_warning_dark",
  "voicy",
  "recording",
  "transcribing",
  "voicy_warning",
]) {
  await draw(name, 64, new URL(`${name}.png`, resources));
}
await draw("app-icon-windows", 1024, new URL("logo.png", icons));
await draw("app-icon-macos", 1024, new URL("app-icon-macos.png", out));
for (const px of [16, 20, 24, 32]) {
  await draw("app-icon-small", px, new URL(`small-${px}.png`, out));
}
// The installer's side panel and page header, drawn at twice their size.
const mark = readFileSync(new URL("mark-ink.svg", out), "utf8");
const paper = readFileSync(new URL("mark-paper.svg", out), "utf8");
const word = readFileSync(new URL("wordmark-paper.svg", out), "utf8");
for (const [name, w, h, body] of [
  [
    "installer-side",
    164,
    314,
    `<body style="background:#1b1a18">
      <div style="position:absolute;left:20px;top:24px;width:46px">${paper}</div>
      <div style="position:absolute;left:20px;bottom:22px;width:78px">${word}</div>
      <div style="position:absolute;left:20px;right:20px;bottom:64px;display:flex;gap:3px;align-items:flex-end">${[
        2, 3, 5, 4, 7, 9, 8, 10, 7, 8, 5, 6, 4, 3, 2,
      ]
        .map(
          (n) =>
            `<i style="flex:1;height:${n * 7}px;background:repeating-linear-gradient(to top,#ece7dc 0 5px,transparent 5px 7px)"></i>`,
        )
        .join("")}</div>`,
  ],
  [
    "installer-header",
    150,
    57,
    `<body style="background:#fff"><div style="position:absolute;right:14px;top:11px;width:35px">${mark}</div>`,
  ],
]) {
  await page.setViewportSize({ width: w * 2, height: h * 2 });
  await page.setContent(
    `<style>*{margin:0}svg{width:100%;height:auto;display:block}html{zoom:2}</style>${body}`,
  );
  const target = new URL(`${name}.png`, out);
  await page.screenshot({
    path: decodeURIComponent(target.pathname).replace(/^\/(\w:)/, "$1"),
  });
}
await browser.close();
