import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

import { lintText } from "#template-lint/src/engine/lint-file.js";
import { implementedRuleIds, loadRule } from "#template-lint/src/registry.js";

import { casesFileOf, expectedFileOf } from "./template-lint/paths.js";

const DEFAULT_FILENAME = "Case.svelte";

function withoutFix({ fix, ...message }) {
  return message;
}

/** The engine's result for one case, in the shape the ESLint recordings use */
async function engineResult({ ruleId, testCase }) {
  const rule = await loadRule(ruleId);
  const rules = [
    {
      id: ruleId,
      rule,
      options: testCase.options ?? []
    }
  ];
  const filename = testCase.filename ?? DEFAULT_FILENAME;
  const { messages } = lintText({
    text: testCase.code,
    filename,
    rules
  });
  const { output } = lintText({
    text: testCase.code,
    filename,
    rules,
    isFix: true
  });
  return {
    messages: messages.map(withoutFix),
    output
  };
}

for (const ruleId of implementedRuleIds()) {
  test(`${ruleId} matches ESLint on every recorded case`, async () => {
    const casesFile = casesFileOf(ruleId);
    const expectedFile = expectedFileOf(ruleId);
    assert.ok(existsSync(casesFile), `${ruleId} has no cases at ${casesFile}`);
    assert.ok(existsSync(expectedFile), `${ruleId} has no recording: run node test/template-lint/record.js ${ruleId}`);

    const { CASES } = await import(pathToFileURL(casesFile).href);
    const expected = JSON.parse(readFileSync(expectedFile, "utf8"));
    assert.equal(CASES.length, expected.length, `${ruleId}: cases changed since recording`);
    for (const [i, testCase] of CASES.entries()) {
      const actual = await engineResult({
        ruleId,
        testCase
      });
      const { name, ...want } = expected[i];
      assert.deepEqual(actual, want, `${ruleId}: ${name}`);
    }
  });
}
