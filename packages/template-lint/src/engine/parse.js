import * as typescriptParser from "@typescript-eslint/parser";
import * as svelteParser from "svelte-eslint-parser";
import * as vueParser from "vue-eslint-parser";

export const FileKind = Object.freeze({
  SVELTE: "svelte",
  SVELTE_MODULE: "svelte-module",
  VUE: "vue"
});

const SVELTE_MODULE_TS = /\.svelte\.ts$/u;
const SVELTE_MODULE_JS = /\.svelte\.js$/u;
const SVELTE_FILE = /\.svelte$/u;
const VUE_FILE = /\.vue$/u;

/** Which preset and parser a path gets, or null when the template linter has nothing to say about it */
export function kindOf(filename) {
  if (SVELTE_FILE.test(filename)) {
    return FileKind.SVELTE;
  }

  if (SVELTE_MODULE_TS.test(filename) || SVELTE_MODULE_JS.test(filename)) {
    return FileKind.SVELTE_MODULE;
  }

  return VUE_FILE.test(filename) ? FileKind.VUE : null;
}

const SCRIPT_OPTIONS = {
  ecmaVersion: "latest",
  sourceType: "module",
  range: true,
  loc: true,
  tokens: true,
  comment: true
};

/**
 * Parses one file the way the ESLint presets did: `.svelte` and `.svelte.js` through svelte-eslint-parser with the
 * TypeScript parser for scripts, `.svelte.ts` through the TypeScript parser alone (Svelte's parser cannot read its
 * types), `.vue` through vue-eslint-parser with the TypeScript parser for scripts.
 */
export function parseFile({ text, filename }) {
  const kind = kindOf(filename);
  if (kind === FileKind.VUE) {
    return vueParser.parseForESLint(text, {
      ...SCRIPT_OPTIONS,
      parser: typescriptParser,
      eslintScopeManager: true,
      filePath: filename
    });
  }

  const isTypeScriptModule = SVELTE_MODULE_TS.test(filename);
  if (isTypeScriptModule) {
    return typescriptParser.parseForESLint(text, {
      ...SCRIPT_OPTIONS,
      filePath: filename
    });
  }

  return svelteParser.parseForESLint(text, {
    ...SCRIPT_OPTIONS,
    parser: typescriptParser,
    filePath: filename
  });
}
