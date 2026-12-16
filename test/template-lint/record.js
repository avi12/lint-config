import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

import typescriptParser from "@typescript-eslint/parser";
import { Linter } from "eslint";
import sveltePlugin from "eslint-plugin-svelte";
import unusedImports from "eslint-plugin-unused-imports";
import vuePlugin from "eslint-plugin-vue";
import svelteParser from "svelte-eslint-parser";
import vueParser from "vue-eslint-parser";

import expandSvelteBlock from "#template-lint/rules/house/expand-svelte-block.js";
import noPaddedTag from "#template-lint/rules/house/no-padded-tag.js";

import { casesFileOf, expectedFileOf, toEngineRuleId } from "./paths.js";

const HOUSE_PLUGIN = {
  rules: {
    "expand-svelte-block": expandSvelteBlock,
    "no-padded-tag": noPaddedTag
  }
};
const SHARED_PLUGINS = {
  house: HOUSE_PLUGIN,
  "unused-imports": unusedImports
};

/** The ESLint config the presets used, with only `ruleId` (plus the plugins' system rules) turned on */
function configFor({ ruleId, options }) {
  const rules = { [ruleId]: ["error", ...options] };
  return [
    {
      linterOptions: {
        noInlineConfig: true
      }
    },
    {
      files: ["**/*.svelte", "**/*.svelte.js"],
      processor: sveltePlugin.processors.svelte,
      languageOptions: {
        parser: svelteParser,
        parserOptions: {
          parser: typescriptParser
        }
      },
      plugins: {
        ...SHARED_PLUGINS,
        svelte: sveltePlugin
      },
      rules: {
        "svelte/system": "error",
        ...rules
      }
    },
    {
      files: ["**/*.svelte.ts"],
      languageOptions: {
        parser: typescriptParser
      },
      plugins: {
        ...SHARED_PLUGINS,
        svelte: sveltePlugin
      },
      rules
    },
    {
      files: ["**/*.vue"],
      processor: vuePlugin.processors.vue,
      languageOptions: {
        parser: vueParser,
        parserOptions: {
          parser: typescriptParser,
          sourceType: "module"
        }
      },
      plugins: {
        ...SHARED_PLUGINS,
        vue: vuePlugin
      },
      rules
    }
  ];
}

function simplify(message) {
  return {
    ruleId: message.ruleId,
    message: message.message,
    line: message.line,
    column: message.column,
    endLine: message.endLine ?? message.line,
    endColumn: message.endColumn ?? message.column
  };
}

/** Runs ESLint on one case: its findings for the rule under test, and the text `--fix` leaves (null when unchanged) */
export function eslintResult({ ruleId, testCase }) {
  const linter = new Linter({ configType: "flat" });
  const config = configFor({
    ruleId,
    options: testCase.options ?? []
  });
  const filename = testCase.filename ?? "Case.svelte";
  const messages = linter
    .verify(testCase.code, config, { filename })
    .filter(message => message.ruleId !== "svelte/system");
  const fixed = linter.verifyAndFix(testCase.code, config, { filename });
  return {
    messages: messages.map(simplify),
    output: fixed.fixed ? fixed.output : null
  };
}

/** Records ESLint's result for every case of `ruleId` into its expected file */
export async function record(ruleId) {
  const { CASES } = await import(pathToFileURL(casesFileOf(ruleId)).href);
  const expected = CASES.map(testCase => ({
    name: testCase.name,
    ...eslintResult({
      ruleId,
      testCase
    })
  }));
  const file = expectedFileOf(ruleId);
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, `${JSON.stringify(expected, null, 2)}\n`);
  return expected;
}

const isMain = process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url;
if (isMain) {
  for (const id of process.argv.slice(2)) {
    const expected = await record(toEngineRuleId(id));
    process.stdout.write(`${id}: ${expected.length} cases recorded\n`);
  }
}
