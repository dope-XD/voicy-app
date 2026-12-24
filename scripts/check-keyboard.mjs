// Tabs through every page: each control must be reachable and show a ring.
// Needs `bun run dev` running: node scripts/check-keyboard.mjs
import { chromium } from "playwright-core";
const b = await chromium.launch({
  channel: "chrome",
  headless: true,
  args: ["--disable-gpu"],
});
const p = await b.newPage({ viewport: { width: 880, height: 620 } });
let bad = 0;
for (let i = 0; i < 7; i++) {
  await p.goto(
    `http://localhost:1420/preview.html?page=${["Home", "History", "Notes", "Dictionary", "Style", "Learning", "Settings"][i]}`,
  );
  await p.waitForSelector("nav button, aside button");
  await p.waitForTimeout(700);
  const tabs = i === 6 ? await p.locator("main nav button").count() : 1;
  for (let t = 0; t < tabs; t++) {
    if (i === 6) await p.locator("main nav button").nth(t).click();
    await p.waitForTimeout(250);
    await p.evaluate(() => {
      document.activeElement?.blur();
      window.scrollTo(0, 0);
    });
    const total = await p.evaluate(
      () =>
        [
          ...document.querySelectorAll(
            "button,a[href],input,textarea,select,[tabindex]:not([tabindex='-1'])",
          ),
        ].filter((e) => !e.disabled && e.offsetParent && e.tabIndex >= 0)
          .length,
    );
    const seen = new Set();
    let noRing = new Set(),
      off = new Set(),
      first = null,
      left = 0;
    for (let k = 0; k < total + 25; k++) {
      await p.keyboard.press("Tab");
      const r = await p.evaluate(() => {
        const e = document.activeElement;
        if (!e || e === document.body) return null;
        e.dataset.kid ??= String(Math.random());
        const s = getComputedStyle(e),
          lab = e.closest("label");
        const near = [
          e,
          e.parentElement,
          e.nextElementSibling,
          lab,
          e.closest("[class*='focus-within:']"),
        ]
          .filter(Boolean)
          .map((x) => getComputedStyle(x));
        const ring = near.some(
          (c) =>
            (c.outlineStyle !== "none" && parseFloat(c.outlineWidth) > 0) ||
            (/rgb/.test(c.boxShadow) && c.boxShadow !== "none"),
        );
        const q = e.getBoundingClientRect();
        const n = (
          e.getAttribute("aria-label") ||
          e.innerText ||
          e.placeholder ||
          e.tagName + " " + (e.type || "")
        )
          .trim()
          .slice(0, 40);
        return {
          id: e.dataset.kid,
          n,
          ring,
          off: q.bottom < 0 || q.top > innerHeight,
          o: s.outlineStyle,
        };
      });
      if (!r) {
        // Past the last control; a page that focuses a field starts midway.
        if (seen.size && ++left > 1) break;
        continue;
      }
      if (r.id === first) break;
      first ??= r.id;
      seen.add(r.id);
      if (!r.ring) noRing.add(r.n);
      if (r.off) off.add(r.n);
    }
    bad += noRing.size + off.size;
    console.log(
      `page ${i}.${t}: reached ${seen.size} of ${total}`,
      noRing.size ? "NO RING: " + [...noRing].join(" | ") : "",
      off.size ? "OFF SCREEN: " + [...off].join(" | ") : "",
    );
  }
}
await b.close();
console.log(bad, "problems");
