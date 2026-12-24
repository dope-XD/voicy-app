/**
 * Opens every page of preview.html in the installed Chrome and reports text
 * with too little contrast, clipped or tiny text, and controls without a name.
 *
 *   bun run dev          (in another terminal)
 *   node scripts/check-ui.mjs [locale]
 */
import { chromium } from "playwright-core";

const locale = process.argv[2] ?? "en";
const PAGES = [
  "Home",
  "History",
  "Notes",
  "Dictionary",
  "Style",
  "Learning",
  "Settings",
  "Settings:1",
  "Settings:2",
  "Settings:3",
];

const inspect = () => {
  const rgba = (c) => {
    const ctx = (window.__c ??= document
      .createElement("canvas")
      .getContext("2d", { willReadFrequently: true }));
    ctx.clearRect(0, 0, 1, 1);
    ctx.fillStyle = c;
    ctx.fillRect(0, 0, 1, 1);
    const d = ctx.getImageData(0, 0, 1, 1).data;
    return [d[0], d[1], d[2], d[3] / 255];
  };
  const over = (a, b) => [
    ...[0, 1, 2].map((i) => a[i] * a[3] + b[i] * (1 - a[3])),
    1,
  ];
  const lum = (c) => {
    const [r, g, b] = c
      .slice(0, 3)
      .map((v) => v / 255)
      .map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const backdrop = (el) => {
    const layers = [];
    for (let e = el; e; e = e.parentElement) {
      const c = rgba(getComputedStyle(e).backgroundColor);
      if (c[3] > 0) layers.push(c);
      if (c[3] === 1) break;
    }
    return layers.reverse().reduce((b, l) => over(l, b), [255, 255, 255, 1]);
  };
  const out = [];
  const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) {
    const text = walk.currentNode.nodeValue.trim();
    const el = walk.currentNode.parentElement;
    if (!text || !el || /^(SCRIPT|STYLE)$/.test(el.tagName)) continue;
    const box = el.getBoundingClientRect();
    const css = getComputedStyle(el);
    if (box.width <= 1 || css.visibility === "hidden") continue;
    let alpha = 1;
    let quiet = false;
    for (let e = el; e; e = e.parentElement) {
      alpha *= Number(getComputedStyle(e).opacity);
      quiet ||= e.matches(
        ":disabled, [aria-disabled=true], [aria-hidden=true]",
      );
    }
    if (!alpha || quiet) continue;
    const bg = backdrop(el);
    const fg = rgba(css.color);
    fg[3] *= alpha;
    const [a, b] = [lum(over(fg, bg)), lum(bg)];
    const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
    const size = parseFloat(css.fontSize);
    const large = size >= 24 || (size >= 18.6 && Number(css.fontWeight) >= 700);
    const what = text.slice(0, 40);
    if (ratio < (large ? 3 : 4.5))
      out.push(`contrast ${ratio.toFixed(2)}  "${what}"`);
    if (size < 11) out.push(`tiny ${size}px  "${what}"`);
    if (
      el.scrollWidth > el.clientWidth + 1 &&
      css.overflowX === "hidden" &&
      css.textOverflow !== "ellipsis"
    )
      out.push(`clipped  "${what}"`);
    if (box.right > innerWidth + 1 || box.left < -1)
      out.push(`off screen  "${what}"`);
  }
  for (const el of document.querySelectorAll(
    "button, input, select, textarea, a[href], [role=switch], [role=radio]",
  )) {
    if (!el.getClientRects().length) continue;
    const name =
      el.getAttribute("aria-label") ||
      el.getAttribute("aria-labelledby") ||
      el.textContent.trim() ||
      el.labels?.[0]?.textContent.trim() ||
      el.title ||
      el.placeholder;
    if (!name)
      out.push(`no name  ${el.outerHTML.replace(/\s+/g, " ").slice(0, 110)}`);
  }
  if (document.documentElement.scrollWidth > innerWidth + 1)
    out.push(`page scrolls sideways (${document.documentElement.scrollWidth})`);
  return [...new Set(out)];
};

const browser = await chromium.launch({
  channel: "chrome",
  args: ["--disable-gpu"],
});
let bad = 0;
await Promise.all(
  ["light", "dark"].map(async (theme) => {
    const context = await browser.newContext({
      viewport: { width: 880, height: 620 },
      reducedMotion: "reduce",
    });
    const page = await context.newPage();
    for (const name of PAGES) {
      const [target, tab] = name.split(":");
      await page.goto(
        `http://localhost:1420/preview.html?page=${target}&theme=${theme}&lang=${locale}`,
      );
      await page.waitForSelector("nav button, aside button");
      await page.waitForTimeout(500);
      if (tab) {
        await page.locator("main nav button").nth(Number(tab)).click();
        await page.waitForTimeout(300);
      }
      const found = await page.evaluate(inspect);
      bad += found.length;
      for (const f of found) console.log(`${theme} ${name}: ${f}`);
    }
    await context.close();
  }),
);
await browser.close();
console.log(bad ? `${bad} to look at` : "Nothing to report");
