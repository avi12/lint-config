import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, matchesGlob, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { readConsumerConfig, ruleEntriesFor } from "#template-lint/src/config.js";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const MAX_BUFFER = 64 * 1024 * 1024;
const BINARIES = {
  templateLint: join(ROOT, "packages", "template-lint", "bin", "template-lint.js"),
  oxlint: join(ROOT, "node_modules", "oxlint", "bin", "oxlint"),
  oxfmt: join(ROOT, "node_modules", "oxfmt", "bin", "oxfmt")
};
const OXFMT_CONFIG = join(ROOT, "packages", "oxfmt-config", "oxfmt.json");

export const FIXTURES = join(ROOT, "test", "fixtures");
export const TS_ONLY = join(FIXTURES, "ts-only");
export const TS_SVELTE = join(FIXTURES, "ts-svelte");
export const TS_VUE = join(FIXTURES, "ts-vue");

function run({ tool, args, cwd }) {
  const { stdout } = spawnSync(process.execPath, [BINARIES[tool], ...args], {
    cwd,
    encoding: "utf8",
    maxBuffer: MAX_BUFFER,
    env: {
      ...process.env,
      NO_COLOR: "",
      FORCE_COLOR: "0"
    }
  });
  return stdout;
}

const TEMPLATE_LINT_LINE = /^[^:]+:(?<line>\d+):\d+: error (?<plugin>[\w@/-]+)\((?<rule>[^)]+)\):/u;

/** template-lint findings as `ruleId@line`, parsed from its oxlint-style lines. */
export function templateLintFindings({ cwd, files }) {
  const out = run({
    tool: "templateLint",
    args: files,
    cwd
  });
  return out
    .split("\n")
    .map(line => TEMPLATE_LINT_LINE.exec(line)?.groups)
    .filter(Boolean)
    .map(({ line, plugin, rule }) => `${plugin === "eslint" ? rule : `${plugin}/${rule}`}@${line}`);
}

/** oxlint findings as `rule@line`, parsed from the JSON formatter. */
export function oxlintFindings({ cwd, files }) {
  const out = run({
    tool: "oxlint",
    args: ["-f", "json", ...files],
    cwd
  });
  const { diagnostics } = JSON.parse(out.slice(out.indexOf("{")));
  return diagnostics.map(({ code, labels }) => `${code}@${labels[0]?.span.line ?? 0}`);
}

export function templateLintFix({ cwd, files }) {
  run({
    tool: "templateLint",
    args: ["--fix", ...files],
    cwd
  });
}

export function oxlintFix({ cwd, files }) {
  run({
    tool: "oxlint",
    args: ["--fix", ...files],
    cwd
  });
}

export function oxfmtFix({ cwd, files }) {
  run({
    tool: "oxfmt",
    args: ["-c", OXFMT_CONFIG, ...files],
    cwd
  });
}

/** The rules template-lint has switched on for a file, mapped to their JSON options. */
export function templateLintRules({ cwd, file }) {
  const entries = ruleEntriesFor({
    filename: join(cwd, file),
    cwd,
    consumer: readConsumerConfig(cwd)
  });
  const rules = new Map();
  for (const [name, value] of Object.entries(entries)) {
    const [severity, ...options] = Array.isArray(value) ? value : [value];
    const isOn = [1, 2, "warn", "error"].includes(severity);
    if (isOn) {
      rules.set(name, JSON.stringify(options));
    }
  }
  return rules;
}

function applyOxlintRules({ rules, entries }) {
  for (const [name, value] of Object.entries(entries ?? {})) {
    const [severity, ...options] = Array.isArray(value) ? value : [value];
    const isOn = ["deny", "warn", "error"].includes(severity);
    if (isOn) {
      rules.set(name, JSON.stringify(options));
    } else {
      rules.delete(name);
    }
  }
}

function collectOxlintRules({ configPath, rules, file }) {
  const config = JSON.parse(readFileSync(configPath, "utf8"));
  for (const parent of config.extends ?? []) {
    collectOxlintRules({
      configPath: resolve(dirname(configPath), parent),
      rules,
      file
    });
  }
  applyOxlintRules({
    rules,
    entries: config.rules
  });
  for (const override of config.overrides ?? []) {
    const isApplicable = file !== undefined && override.files.some(glob => matchesGlob(file, glob));
    if (isApplicable) {
      applyOxlintRules({
        rules,
        entries: override.rules
      });
    }
  }
  return rules;
}

/** The rules oxlint has switched on for `file` (every file when absent) after following a directory's `extends` chain and the overrides that match, mapped to their JSON options. */
export function oxlintRules({ cwd, file }) {
  return collectOxlintRules({
    configPath: join(cwd, ".oxlintrc.json"),
    rules: new Map(),
    file
  });
}

/** naming/convention findings for one TypeScript source under the given rule options. */
export function namingFindings({ options, source, filename = "sample.ts" }) {
  const directory = mkdtempSync(join(tmpdir(), "naming-"));
  try {
    const config = {
      extends: [join(TS_ONLY, "..", "..", "..", "packages", "oxlint-plugin-naming", "preset.json")],
      rules: {
        "naming/convention": ["error", options]
      }
    };
    writeFileSync(join(directory, ".oxlintrc.json"), JSON.stringify(config));
    writeFileSync(join(directory, filename), source);
    return oxlintFindings({
      cwd: directory,
      files: [filename]
    });
  } finally {
    rmSync(directory, {
      recursive: true,
      force: true
    });
  }
}

/** Findings for one source under a config that extends the shipped presets by path; `files` may hold subfolders. */
export function lintSource({ source, filename = "sample.ts", extend = ["oxlint.json"], overrides = [] }) {
  const directory = mkdtempSync(join(tmpdir(), "source-"));
  try {
    const presets = join(TS_ONLY, "..", "..", "..", "packages", "oxlint-config");
    const config = {
      extends: extend.map(preset => join(presets, preset)),
      overrides
    };
    writeFileSync(join(directory, ".oxlintrc.json"), JSON.stringify(config));
    mkdirSync(dirname(join(directory, filename)), { recursive: true });
    writeFileSync(join(directory, filename), source);
    return oxlintFindings({
      cwd: directory,
      files: [filename]
    });
  } finally {
    rmSync(directory, {
      recursive: true,
      force: true
    });
  }
}
