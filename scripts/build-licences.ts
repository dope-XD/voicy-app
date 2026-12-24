/**
 * Collects the licence of everything Voicy ships into
 * src/assets/licences.json, which Settings > About shows.
 *
 *   bun run build:licences          write the file
 *
 * Run it after adding or updating a dependency. Needs cargo and node_modules.
 */
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const ROOT = join(import.meta.dir, "..");
const OUT = join(ROOT, "src/assets/licences.json");

type Item = {
  name: string;
  version: string;
  licence: string;
  /** Index into `texts`; -1 when the package ships no licence file. */
  text: number;
  /** Its home page, only when there is no text to show. */
  url?: string;
};

const texts: string[] = [];
const items = new Map<string, Item>();

/** Same licence, different line wrapping: keep one copy. */
const keys = new Map<string, number>();
const textId = (raw: string) => {
  const text = raw.replace(/\r\n/g, "\n").trim();
  const key = text.replace(/\s+/g, " ").toLowerCase();
  let id = keys.get(key);
  if (id === undefined) {
    id = texts.push(text) - 1;
    keys.set(key, id);
  }
  return id;
};

const LICENCE_FILE = /^(licen[cs]e|copying|notice|unlicense)/i;

/** A package's own licence files. MIT first: it is the one we rely on. */
const readLicence = (dir: string) => {
  if (!existsSync(dir)) return "";
  const files = readdirSync(dir, { withFileTypes: true })
    .filter((f) => f.isFile() && LICENCE_FILE.test(f.name))
    .map((f) => f.name)
    .filter((f) => !/\.(rs|ts|js|json|html)$/i.test(f));
  const notice = files.filter((f) => /^notice/i.test(f));
  const licences = files.filter((f) => !/^notice/i.test(f));
  const mit = licences.find((f) => /mit/i.test(f));
  const pick = mit ? [mit] : licences;
  return [...pick, ...notice]
    .map((f) => readFileSync(join(dir, f), "utf8"))
    .join("\n\n");
};

const add = (
  name: string,
  version: string,
  licence: string,
  text: string,
  url?: string | null,
) => {
  items.set(`${name}@${version}`, {
    name,
    version,
    licence,
    text: text.trim() ? textId(text) : -1,
    ...(text.trim() || !url ? {} : { url }),
  });
};

// ---- Voicy itself, with the notice of the app it started from
add("Voicy", "", "MIT", readFileSync(join(ROOT, "LICENSE"), "utf8"));

// ---- fonts
for (const [name, file] of [
  ["Hanken Grotesk", "HankenGrotesk-OFL.txt"],
  ["IBM Plex Mono", "IBMPlexMono-OFL.txt"],
])
  add(
    name,
    "",
    "OFL-1.1",
    readFileSync(join(ROOT, "src/assets/fonts", file), "utf8"),
  );

// ---- Rust
type Meta = {
  packages: {
    id: string;
    name: string;
    version: string;
    license: string | null;
    repository: string | null;
    manifest_path: string;
  }[];
  resolve: {
    root: string;
    nodes: {
      id: string;
      deps: { pkg: string; dep_kinds: { kind: string | null }[] }[];
    }[];
  };
};
const meta = JSON.parse(
  execFileSync("cargo", ["metadata", "--format-version", "1", "--locked"], {
    cwd: join(ROOT, "src-tauri"),
    maxBuffer: 1 << 28,
    stdio: ["ignore", "pipe", "ignore"],
  }).toString(),
) as Meta;
const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]));
// What ends up in the program: normal dependencies, not build or test tools.
const shipped = new Set<string>();
const queue = [meta.resolve.root];
while (queue.length) {
  const id = queue.pop()!;
  if (shipped.has(id)) continue;
  shipped.add(id);
  for (const d of nodes.get(id)?.deps ?? [])
    if (d.dep_kinds.some((k) => k.kind === null)) queue.push(d.pkg);
}
for (const p of meta.packages) {
  if (!shipped.has(p.id) || p.id === meta.resolve.root) continue;
  const dir = dirname(p.manifest_path);
  // Bundled C and C++ sources carry their own licence.
  const vendored = p.name.endsWith("-sys")
    ? findNested(dir, 3).map((d) => readLicence(d))
    : [];
  add(
    p.name,
    p.version,
    (p.license ?? "").replace(/\//g, " OR ").replace(/\s+/g, " "),
    [readLicence(dir), ...vendored].filter(Boolean).join("\n\n"),
    p.repository,
  );
}

function findNested(dir: string, depth: number): string[] {
  if (!depth) return [];
  return readdirSync(dir, { withFileTypes: true })
    .filter((f) => f.isDirectory() && !/^(target|tests?|\.)/.test(f.name))
    .flatMap((f) => {
      const sub = join(dir, f.name);
      return [
        ...(readLicence(sub) ? [sub] : []),
        ...findNested(sub, depth - 1),
      ];
    });
}

// ---- npm: production dependencies and theirs
const seen = new Set<string>();
const walk = (name: string, from: string) => {
  let at = from;
  let dir = "";
  while (!dir) {
    const here = join(at, "node_modules", name);
    if (existsSync(join(here, "package.json"))) dir = here;
    else if (dirname(at) === at) return;
    else at = dirname(at);
  }
  if (seen.has(dir)) return;
  seen.add(dir);
  const pkg = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
  add(
    pkg.name,
    pkg.version,
    typeof pkg.license === "string" ? pkg.license : (pkg.license?.type ?? ""),
    readLicence(dir),
    `https://www.npmjs.com/package/${pkg.name}`,
  );
  for (const d of Object.keys(pkg.dependencies ?? {})) walk(d, dir);
};
const root = JSON.parse(readFileSync(join(ROOT, "package.json"), "utf8"));
// The CSS and build tools run while building; nothing of them ships.
const BUILD_ONLY = new Set(["@tailwindcss/vite", "tailwindcss"]);
for (const d of Object.keys(root.dependencies))
  if (!BUILD_ONLY.has(d)) walk(d, ROOT);

const [first, ...rest] = [...items.values()];
const list = [
  first,
  ...rest.sort((a, b) => a.name.localeCompare(b.name, "en")),
];
writeFileSync(OUT, JSON.stringify({ items: list, texts }) + "\n");
console.log(
  `${list.length} packages, ${texts.length} licence texts, ` +
    `${list.filter((i) => i.text < 0).length} without a file, ` +
    `${Math.round(readFileSync(OUT).length / 1024)} KB`,
);
const odd = list.filter((i) => /GPL|SSPL|BUSL|CC-BY-NC/i.test(i.licence));
if (odd.length)
  console.log(
    "Look at:",
    odd.map((i) => `${i.name} (${i.licence})`).join(", "),
  );
