import { readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const web = join(dirname(fileURLToPath(import.meta.url)), "..");
const catalogue = JSON.parse(readFileSync(join(web, "../../crates/core/src/i18n/en.json"), "utf8"));

const BUILT = ["status.", "style.", "liking.", "occasion.", "sort.", "reason.", "theme.", "class.", "site.", "fault.", "form.weight.", "share.problem."];

const sources = [];
(function walk(dir) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path);
    else if (/\.(svelte|ts)$/.test(name) && !name.endsWith(".generated.ts")) sources.push(path);
  }
})(join(web, "src"));

const problems = [];
const used = new Set();

for (const file of sources) {
  const text = readFileSync(file, "utf8");
  const at = (index) => `${relative(web, file)}:${text.slice(0, index).split("\n").length}`;
  for (const match of text.matchAll(/\bt\(\s*"([^"]+)"/g)) {
    if (!(match[1] in catalogue)) problems.push(`${at(match.index)}: "${match[1]}" is not in the catalogue`);
  }
  for (const match of text.matchAll(/\bplural\(\s*"([^"]+)"/g)) {
    for (const form of ["one", "other"]) {
      const key = `${match[1]}.${form}`;
      used.add(key);
      if (!(key in catalogue)) problems.push(`${at(match.index)}: "${key}" is not in the catalogue`);
    }
  }
  for (const match of text.matchAll(/"([a-zA-Z][\w-]*(?:\.[\w-]+)+)"/g)) used.add(match[1]);
}

for (const key of Object.keys(catalogue)) {
  if (!used.has(key) && !BUILT.some((prefix) => key.startsWith(prefix))) problems.push(`en.json: "${key}" is not used by the shell`);
}

const keys = Object.keys(catalogue);
if (keys.join("\n") !== [...keys].sort().join("\n")) problems.push("en.json: the keys are not in order");

if (problems.length) {
  console.error(problems.join("\n"));
  console.error(`\ncheck-i18n: ${problems.length} problem${problems.length === 1 ? "" : "s"}. Every string the shell shows is a key in crates/core/src/i18n/en.json.`);
  process.exit(1);
}
console.log("check-i18n: clean");
