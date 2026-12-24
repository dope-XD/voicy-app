// Fails if the name of the app Voicy started from shows up anywhere it
// shouldn't. The exceptions are the only places it has to stay.
import { execSync } from "child_process";
import fs from "fs";

/** Files that may contain it. */
const FILES = [
  /(^|\/)LICENSE$/, // copyright notices, required by the licences
  /(^|\/)licences\.json$/, // the same notices, shown in Settings
  /^scripts\/check-names\.ts$/,
  /catalog\.json$/, // model repositories on Hugging Face
];

/** Text that may contain it, anywhere. */
const ALLOWED = [
  /models--handy-computer--[\w.-]+/g, // Hugging Face's cache folder names
  /handy-computer\/[\w.-]+/g, // model repositories
  /blob\.handy\.computer/g, // model downloads
  /handy_keys/g, // a setting saved before 1.2
  /`handy\.\$\{key\}`/g, // browser storage saved before 1.2
  /handy\.log/g, // the log file before 1.2
  /cjpais\/(hf-hub|tao)/g, // forks Cargo builds from
];
const NAME = /handy|cjpais/i;

const files = execSync("git ls-files -co --exclude-standard", {
  encoding: "utf8",
  maxBuffer: 1 << 26,
})
  .split("\n")
  .filter((f) => f && fs.existsSync(f));

const found: string[] = [];
for (const file of files) {
  if (NAME.test(file)) found.push(`${file}: file name`);
  if (FILES.some((re) => re.test(file))) continue;
  const text = fs.readFileSync(file);
  if (text.includes(0)) continue;
  text
    .toString("utf8")
    .split("\n")
    .forEach((line, i) => {
      const rest = ALLOWED.reduce((s, re) => s.replace(re, ""), line);
      if (NAME.test(rest))
        found.push(`${file}:${i + 1}: ${line.trim().slice(0, 120)}`);
    });
}

if (found.length) {
  console.error(
    `Old name found in ${found.length} places:\n${found.join("\n")}`,
  );
  process.exit(1);
}
console.log(`No old names in ${files.length} files.`);
