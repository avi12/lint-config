import { existsSync, readFileSync } from "node:fs";
import path from "node:path";

import { kindOf } from "./engine/parse.js";
import { loadRule } from "./registry.js";

export const CONSUMER_CONFIG = ".templatelintrc.json";

const PRESETS = Object.fromEntries(
  ["svelte", "svelte-module", "vue"].map(kind => [
    kind,
    JSON.parse(readFileSync(new URL(`../presets/${kind}.json`, import.meta.url), "utf8")).rules
  ])
);

const Severity = Object.freeze({
  OFF: "off",
  ERROR: "error"
});

function isOff(entry) {
  const level = Array.isArray(entry) ? entry[0] : entry;
  return level === Severity.OFF || level === 0;
}

function optionsOf(entry) {
  return Array.isArray(entry) ? entry.slice(1) : [];
}

/**
 * The consumer's `.templatelintrc.json`, oxlint's shape: `ignorePatterns`, `rules` over the presets, and `overrides`
 * of `{ files, rules }` matched against the path relative to `cwd`. A missing file is an empty config.
 */
export function readConsumerConfig(cwd) {
  const file = path.join(cwd, CONSUMER_CONFIG);
  const config = existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : {};
  return {
    ignorePatterns: config.ignorePatterns ?? [],
    rules: config.rules ?? {},
    overrides: config.overrides ?? []
  };
}

/** The rule entries in force for one file: its preset, then the consumer's rules, then each matching override */
export function ruleEntriesFor({ filename, cwd, consumer }) {
  const kind = kindOf(filename);
  if (!kind) {
    return {};
  }

  const relative = path.relative(cwd, filename).split(path.sep).join("/");
  const entries = {
    ...PRESETS[kind],
    ...consumer.rules
  };
  for (const override of consumer.overrides) {
    const isMatch = override.files.some(pattern => path.matchesGlob(relative, pattern));
    if (isMatch) {
      Object.assign(entries, override.rules);
    }
  }

  return entries;
}

/** Loads every rule in force for one file; ids with no implementation come back in `missing` */
export async function resolveRules({ filename, cwd, consumer }) {
  const rules = [];
  const missing = [];
  for (const [id, entry] of Object.entries(
    ruleEntriesFor({
      filename,
      cwd,
      consumer
    })
  )) {
    if (isOff(entry)) {
      continue;
    }

    const rule = await loadRule(id);
    if (!rule) {
      missing.push(id);
      continue;
    }

    rules.push({
      id,
      rule,
      options: optionsOf(entry)
    });
  }

  return {
    rules,
    missing
  };
}
