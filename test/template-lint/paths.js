import path from "node:path";
import { fileURLToPath } from "node:url";

import { ruleFileOf } from "#template-lint/src/registry.js";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const LEGACY_PREFIX = "local/";

/** Accepts the ESLint-era `local/*` ids as the engine's `house/*` */
export function toEngineRuleId(id) {
  return id.startsWith(LEGACY_PREFIX) ? `house/${id.slice(LEGACY_PREFIX.length)}` : id;
}

function mirrored({ ruleId, folder, extension }) {
  const ruleFile = ruleFileOf(ruleId);
  if (!ruleFile) {
    throw new Error(`no rule file implements ${ruleId}`);
  }

  return path.join(HERE, folder, ruleFile.replace(/\.js$/u, extension));
}

/** The cases module of a rule, mirroring its file below `rules/` */
export function casesFileOf(ruleId) {
  return mirrored({
    ruleId,
    folder: "cases",
    extension: ".js"
  });
}

/** ESLint's recorded result for a rule's cases */
export function expectedFileOf(ruleId) {
  return mirrored({
    ruleId,
    folder: "expected",
    extension: ".json"
  });
}
