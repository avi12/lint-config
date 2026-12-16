import { globSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";

import { readConsumerConfig, resolveRules } from "./config.js";
import { lintText } from "./engine/lint-file.js";
import { kindOf } from "./engine/parse.js";

const TEMPLATE_FILES = "**/*.{svelte,vue,svelte.ts,svelte.js}";
const BUILT_IN_IGNORES = [
  "**/node_modules/**",
  "**/dist/**",
  "**/build/**",
  "**/coverage/**",
  "**/.svelte-kit/**",
  "**/.worktrees/**",
  "**/.claude/worktrees/**",
  "**/.verify/**"
];
const FIX_FLAG = "--fix";
const ALLOW_MISSING_FLAG = "--allow-missing";

function filesToLint({ args, cwd, consumer }) {
  const ignores = [...BUILT_IN_IGNORES, ...consumer.ignorePatterns];
  const candidates = args.length ? args : globSync(TEMPLATE_FILES, { cwd });
  return candidates
    .map(file => path.relative(cwd, path.resolve(cwd, file)).split(path.sep).join("/"))
    .filter(relative => kindOf(relative) && !ignores.some(pattern => path.matchesGlob(relative, pattern)));
}

/** oxlint's unix line, so avi12-lint reads both tools' findings the same way */
function formatFinding({ file, message }) {
  const [plugin, ...rest] = message.ruleId.includes("/") ? message.ruleId.split("/") : ["eslint", message.ruleId];
  return `${file}:${message.line}:${message.column}: error ${plugin}(${rest.join("/")}): ${message.message}`;
}

/** Lints the given files (or every template file under `cwd`); returns the process exit code */
export async function run({ argv, cwd = process.cwd(), write = text => process.stdout.write(text) }) {
  const isFix = argv.includes(FIX_FLAG);
  const isMissingAllowed = argv.includes(ALLOW_MISSING_FLAG);
  const args = argv.filter(arg => !arg.startsWith("--"));
  const consumer = readConsumerConfig(cwd);
  const missingIds = new Set();
  let findings = 0;
  for (const file of filesToLint({
    args,
    cwd,
    consumer
  })) {
    const filename = path.join(cwd, file);
    const { rules, missing } = await resolveRules({
      filename,
      cwd,
      consumer
    });
    for (const id of missing) {
      missingIds.add(id);
    }

    const text = readFileSync(filename, "utf8");
    const { messages, output } = lintText({
      text,
      filename,
      cwd,
      rules,
      isFix
    });
    if (output !== null) {
      writeFileSync(filename, output);
    }

    for (const message of messages) {
      write(
        `${formatFinding({
          file,
          message
        })}\n`
      );
      findings++;
    }
  }

  const hasMissing = missingIds.size > 0 && !isMissingAllowed;
  if (hasMissing) {
    write(`template-lint: no implementation for ${[...missingIds].sort().join(", ")}\n`);
  }

  return findings || hasMissing ? 1 : 0;
}
