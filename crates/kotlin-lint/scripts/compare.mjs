#!/usr/bin/env node
/**
 * Compares kotlin-lint with the real ktlint 1.8.0 and detekt 1.23.8 jars on a set of Kotlin files and prints, per
 * rule, how many findings each side has and which ones are missing (the jar has, we do not) or extra (we have, the
 * jar does not). A finding is matched on file, line, column and rule; messages are shown, not compared.
 *
 * Usage:
 *   node scripts/compare.mjs --preset <kotlin-config dir> --jars <dir with the two jars> [options] <files...|@list>
 *
 * Options:
 *   --preset <dir>          Preset folder with .editorconfig and detekt.yml (required).
 *   --jars <dir>            Folder with ktlint-1.8.0.jar and detekt-cli-1.23.8-all.jar (required).
 *   --detekt-config <yml>   Consumer detekt config laid over the preset (passed to both sides).
 *   --tool ktlint|detekt|all  Which tool to compare (default all).
 *   --rule <name>           Only this rule (ktlint id such as indent, or detekt name such as MagicNumber).
 *   --bin <path>            The kotlin-lint binary (default target/release/kotlin-lint(.exe); build it first).
 *   --java <path>           The java launcher (default `java` on PATH).
 *   --limit <n>             Findings listed per rule and side (default 8).
 * `@list` is a file with one path a line. Exit code 0 when nothing is missing or extra, 1 otherwise.
 */
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const CHUNK = 150;
const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const options = { tool: "all", java: "java", limit: 8 };
const files = [];
const argv = process.argv.slice(2);
for (let i = 0; i < argv.length; i++) {
  const arg = argv[i];
  if (arg.startsWith("--")) {
    options[arg.slice(2)] = argv[++i];
  } else if (arg.startsWith("@")) {
    files.push(...readFileSync(arg.slice(1), "utf8").split(/\r?\n/).map((line) => line.trim()).filter(Boolean));
  } else {
    files.push(arg);
  }
}
if (!options.preset || !options.jars || files.length === 0) {
  console.error("usage: compare.mjs --preset <dir> --jars <dir> [--detekt-config yml] [--tool t] [--rule r] <files|@list>");
  process.exit(2);
}
const limit = Number(options.limit);
const bin = options.bin ?? [join(root, "target/release/kotlin-lint.exe"), join(root, "target/release/kotlin-lint")].find(existsSync);
const absolute = files.map((file) => resolve(file));
const key = (path, line, column, rule) => `${resolve(path).replaceAll("\\", "/").toLowerCase()}:${line}:${column}:${rule}`;
const parse = (text, pattern) =>
  text.split(/\r?\n/).flatMap((line) => {
    const match = pattern.exec(line.trim());
    return match ? [{ key: key(match[1], match[2], match[3], match[5]), rule: match[5], text: `${match[1]}:${match[2]}:${match[3]} ${match[4]}` }] : [];
  });
const KTLINT = /^(.+?):(\d+):(\d+): (.*) \(standard:([\w-]+)\)$/;
const DETEKT = /^(.+?):(\d+):(\d+): (.*) \[(\w+)\]$/;
const run = (command, args) => {
  const result = spawnSync(command, args, { encoding: "utf8", maxBuffer: 1 << 28 });
  return `${result.stdout}\n${result.stderr}`;
};
const chunks = Array.from({ length: Math.ceil(absolute.length / CHUNK) }, (_, n) => absolute.slice(n * CHUNK, (n + 1) * CHUNK));
const configs = [join(options.preset, "detekt.yml"), ...(options["detekt-config"] ? [options["detekt-config"]] : [])].join(",");

const real = [];
if (options.tool !== "detekt") {
  for (const chunk of chunks) {
    real.push(...parse(run(options.java, ["-jar", join(options.jars, "ktlint-1.8.0.jar"), `--editorconfig=${join(options.preset, ".editorconfig")}`, ...chunk]), KTLINT));
  }
}
if (options.tool !== "ktlint") {
  for (const chunk of chunks) {
    real.push(...parse(run(options.java, ["-jar", join(options.jars, "detekt-cli-1.23.8-all.jar"), "--config", configs, "--input", chunk.join(",")]), DETEKT));
  }
}
const mine = [];
const ours = run(bin, ["--tool", options.tool, "--config-dir", options.preset, ...(options["detekt-config"] ? ["--detekt-config", options["detekt-config"]] : []), ...absolute]);
mine.push(...parse(ours, KTLINT), ...parse(ours, DETEKT));

const wanted = (finding) => !options.rule || finding.rule === options.rule;
const byKey = (list) => new Map(list.filter(wanted).map((finding) => [finding.key, finding]));
const expected = byKey(real);
const actual = byKey(mine);
const rules = [...new Set([...expected.values(), ...actual.values()].map((finding) => finding.rule))].sort();
let isDifferent = false;
for (const rule of rules) {
  const want = [...expected.values()].filter((finding) => finding.rule === rule);
  const have = [...actual.values()].filter((finding) => finding.rule === rule);
  const missing = want.filter((finding) => !actual.has(finding.key));
  const extra = have.filter((finding) => !expected.has(finding.key));
  isDifferent ||= missing.length + extra.length > 0;
  console.log(`${rule.padEnd(34)} jar ${String(want.length).padStart(4)}  ours ${String(have.length).padStart(4)}  missing ${missing.length}  extra ${extra.length}`);
  for (const finding of missing.slice(0, limit)) console.log(`    - ${finding.text}`);
  for (const finding of extra.slice(0, limit)) console.log(`    + ${finding.text}`);
}
console.log(isDifferent ? "DIFFERENT" : "SAME");
process.exit(isDifferent ? 1 : 0);
