import { readdirSync } from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const RULES_DIRECTORY = fileURLToPath(new URL("../rules", import.meta.url));
const CORE_PLUGIN = "core";
const RULE_FILE = /\.js$/u;

/**
 * Every rule file under `rules/<plugin>/**`, keyed by rule id: `<plugin>/<file name>`, or the bare file name for
 * `core` (ESLint's own rules). Folders below the plugin only group rules by concern and never change an id.
 */
function discover() {
  const paths = new Map();
  for (const entry of readdirSync(RULES_DIRECTORY, {
    recursive: true,
    withFileTypes: true
  })) {
    const isRule = entry.isFile() && RULE_FILE.test(entry.name);
    if (!isRule) {
      continue;
    }

    const absolute = path.join(entry.parentPath, entry.name);
    const [plugin] = path.relative(RULES_DIRECTORY, absolute).split(path.sep);
    const name = entry.name.replace(RULE_FILE, "");
    const id = plugin === CORE_PLUGIN ? name : `${plugin}/${name}`;
    if (paths.has(id)) {
      throw new Error(`two rule files claim ${id}: ${paths.get(id)} and ${absolute}`);
    }

    paths.set(id, absolute);
  }

  return paths;
}

let rulePaths;
const loaded = new Map();

/** The ids of every implemented rule */
export function implementedRuleIds() {
  rulePaths ??= discover();
  return [...rulePaths.keys()];
}

/** Loads a rule module by id, once; null when no file implements it */
export async function loadRule(id) {
  rulePaths ??= discover();

  if (loaded.has(id)) {
    return loaded.get(id);
  }

  const file = rulePaths.get(id);
  const rule = file ? (await import(pathToFileURL(file).href)).default : null;
  loaded.set(id, rule);
  return rule;
}

/** Where a rule's file sits below `rules/`, as a posix path, so tests can mirror the layout; null when unknown */
export function ruleFileOf(id) {
  rulePaths ??= discover();
  const file = rulePaths.get(id);
  return file ? path.relative(RULES_DIRECTORY, file).split(path.sep).join("/") : null;
}
