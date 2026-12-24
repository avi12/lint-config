#!/usr/bin/env node
/**
 * Writes damaged copies of Kotlin files, to compare the formatting rules with ktlint on code that breaks them:
 * a clean project says nothing about a rule that never fires. The damage is the same on every run with one seed.
 *
 * Usage: node scripts/mutate.mjs --out <dir> [--count 300] [--edits 12] [--seed 1] <files...|@list>
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";

const options = { count: 300, edits: 12, seed: 1 };
const files = [];
const argv = process.argv.slice(2);
for (let i = 0; i < argv.length; i++) {
  if (argv[i].startsWith("--")) {
    options[argv[i].slice(2)] = argv[++i];
  } else if (argv[i].startsWith("@")) {
    files.push(...readFileSync(argv[i].slice(1), "utf8").split(/\r?\n/).filter(Boolean));
  } else {
    files.push(argv[i]);
  }
}
let state = Number(options.seed);
const below = (limit) => {
  state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
  return Math.floor((state / 2 ** 32) * limit);
};

/** Each damage: where it can happen, and what it writes there. */
const DAMAGE = [
  [/ (?=[-+*/=<>&|?:]+ )/g, ""],
  [/(?<= [-+*/=<>&|?:]+) /g, ""],
  [/, /g, ","],
  [/, /g, " , "],
  [/ \{/g, "{"],
  [/\) \{/g, ")  {"],
  [/\{ (?=\S)/g, "{"],
  [/(?<=\S) \}/g, "}"],
  [/(?<=[\w\])]) (?=\w)/g, "  "],
  [/\((?=\w)/g, "( "],
  [/\((?=\w)/g, "(\n"],
  [/(?<=\w)\)/g, " )"],
  [/(?<=\w)\)/g, "\n)"],
  [/, (?=\w)/g, ",\n"],
  [/: (?=\w)/g, ":"],
  [/: (?=\w)/g, " : "],
  [/\n *\)/g, ")"],
  [/\(\n */g, "("],
  [/,\n */g, ", "],
  [/=\n */g, "= "],
  [/ = (?=\w)/g, " =\n"],
  [/\n +(?=\S)/g, (text) => `${text} `],
  [/\n +(?=\S)/g, (text) => `${text}  `],
  [/\n {2,}(?=\S)/g, (text) => text.slice(0, -2)],
  [/\n +(?=\.)/g, ""],
  [/(?<=\w)\.(?=\w)/g, ".\n"],
  [/(?<=\w)\.(?=\w)/g, " ."],
  [/\n\n/g, "\n"],
  [/\n(?= +\S)/g, "\n\n"],
  [/\{\n/g, "{\n\n"],
  [/\n *\}/g, (text) => `\n${text}`],
  [/\n *\}/g, " }"],
  [/ \?: /g, " ?:\n"],
  [/ && /g, " &&\n"],
  [/ -> /g, "->"],
  [/ -> /g, " ->\n"],
  [/\/\/ /g, "//"],
  [/\/\*\* /g, "/**"],
  [/\bif \(/g, "if("],
  [/ else /g, " else\n"],
  [/\} else/g, "}\nelse"],
  [/\bfun /g, "fun  "],
  [/(?<=<)(?=\w)/g, " "],
  [/(?<=\w)>/g, " >"],
  [/(?<=\w)\?/g, " ?"],
  [/\$(\w+)/g, (text) => `\${${text.slice(1)}}`],
  [/\boverride suspend\b|\bprivate val\b/g, (text) => text.split(" ").reverse().join(" ").replace("val private", "val")],
  [/\n(?=(?: {2})*(?:private |internal |override )*(?:val|fun) )/g, "\n// note\n"],
  [/ by /g, " by  "],
  [/!(?=\w)/g, "! "],
  [/\.\./g, " .. "],
  [/\)(?=: \w)/g, ") "],
  [/::/g, " :: "]
];

mkdirSync(options.out, { recursive: true });
const list = [];
for (let copy = 0; copy < Number(options.count); copy++) {
  const source = files[below(files.length)];
  let text = readFileSync(source, "utf8").replaceAll("\r\n", "\n");
  for (let edit = 0; edit < Number(options.edits); edit++) {
    const [pattern, replacement] = DAMAGE[below(DAMAGE.length)];
    const places = [...text.matchAll(pattern)];
    if (places.length === 0) {
      continue;
    }
    const place = places[below(places.length)];
    const written = typeof replacement === "string" ? replacement : replacement(place[0]);
    text = text.slice(0, place.index) + written + text.slice(place.index + place[0].length);
  }
  const folder = join(options.out, String(copy).padStart(4, "0"));
  mkdirSync(folder, { recursive: true });
  const path = join(folder, basename(source));
  writeFileSync(path, text);
  list.push(path.replaceAll("\\", "/"));
}
writeFileSync(join(options.out, "files.txt"), `${list.join("\n")}\n`);
console.log(`${list.length} files in ${join(options.out, "files.txt")}`);
