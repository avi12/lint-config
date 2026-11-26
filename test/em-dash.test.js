import assert from "node:assert/strict";
import { test } from "node:test";

import { plan } from "lint-config/avi12-lint/plan";
import { findingsOf, isTextChecked } from "lint-config/avi12-lint/text-check";

const DASH = String.fromCodePoint(8212);
const SAMPLES = [
  "a.ts",
  "a.mts",
  "a.cts",
  "a.tsx",
  "a.js",
  "a.mjs",
  "a.cjs",
  "src/App.svelte",
  "src/App.vue",
  "a.astro"
];

test("the text check flags an em dash wherever the removed oxlint and ESLint rules did", () => {
  for (const file of [...SAMPLES, "bin/cli.js", "src/generated/a.ts", "vendor/a.ts"]) {
    assert.equal(isTextChecked(file), true, file);
    const [finding] = findingsOf({
      file,
      text: `const a = 1;\n<p>${DASH}</p> // ${DASH}`
    });
    assert.deepEqual([finding.rule, finding.line], ["no-em-dash", 2], file);
  }
});

test("the text check leaves out what the presets ignored and allows a hyphen", () => {
  for (const file of ["node_modules/a/a.js", "dist/a.js", "build/a.js", ".svelte-kit/a.js", ".verify/a.ts"]) {
    assert.equal(isTextChecked(file), false, file);
  }

  assert.deepEqual(
    findingsOf({
      file: "a.ts",
      text: "const a = 1 - 1; // a - b"
    }),
    []
  );
});

test("a repo with TypeScript only still gets the text check", () => {
  const names = plan({ hasFile: file => file.endsWith(".bin/avi12-lint") }).map(step => step.name);
  assert.ok(names.includes("text-check"));
});
