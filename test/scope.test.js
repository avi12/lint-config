import assert from "node:assert/strict";
import { test } from "node:test";

import { plan } from "lint-config/avi12-lint/plan";
import { rustSteps } from "lint-config/avi12-lint/rust";
import { cargoRoots } from "lint-config/avi12-lint/rust-config";
import { affectsLanguage } from "lint-config/avi12-lint/scope";

const FILES = new Set([".oxlintrc.json", ".oxfmtrc.json", "node_modules/.bin/tsrs", "node_modules/.bin/tsrs-lint"]);

function staged({ changedFiles, removedFiles = [] }) {
  return plan({
    hasFile: file => FILES.has(file),
    isFix: true,
    isStaged: true,
    changedFiles,
    removedFiles
  });
}

function namesOf(steps) {
  return [...new Set(steps.map(({ name }) => name))];
}

test("a staged document starts no type check", () => {
  assert.deepEqual(namesOf(staged({ changedFiles: ["README.md"] })), ["oxfmt"]);
});

test("a staged script is also linted for types across the project, without fixing", () => {
  const steps = staged({ changedFiles: ["src/a.ts"] });
  assert.deepEqual(namesOf(steps), ["oxlint", "oxlint (types, whole project)", "tsrs", "oxfmt"]);
  const project = steps.find(({ name }) => name === "oxlint (types, whole project)");
  assert.ok(!project.command.includes("--fix") && !project.command.includes("src/a.ts"));
});

test("a removed script still reaches the type checks", () => {
  const steps = staged({
    changedFiles: [],
    removedFiles: ["src/gone.ts"]
  });
  assert.deepEqual(namesOf(steps), ["oxlint (types, whole project)", "tsrs"]);
});

test("a lock file or a tool's own config checks the whole project", () => {
  for (const file of ["bun.lock", ".oxlintrc.json"]) {
    const oxlint = staged({ changedFiles: [file] }).find(({ name }) => name === "oxlint");
    assert.equal(oxlint.split, undefined);
  }
});

const MANIFESTS = [
  {
    path: "Cargo.toml",
    text: '[workspace]\nmembers = ["a", "b", "c"]\n'
  },
  {
    path: "a/Cargo.toml",
    text: '[package]\nname = "base"\n'
  },
  {
    path: "b/Cargo.toml",
    text: '[package]\nname = "middle"\n[dependencies]\nbase = { path = "../a" }\n'
  },
  {
    path: "c/Cargo.toml",
    text: '[package]\nname = "top"\n[dependencies.middle]\npath = "../b"\n'
  }
];

test("a changed crate is checked with every crate that builds on it", () => {
  const [clippy] = rustSteps({
    roots: cargoRoots(MANIFESTS),
    tools: {
      clippy: true
    },
    changedFiles: ["a/src/lib.rs"]
  });
  assert.equal(clippy.command.join(" ").match(/-p (?:base|middle|top)/g).length, MANIFESTS.length - 1);
});

test("a language is prepared only for what can reach it", () => {
  const cases = [
    ["rust", "src/a.ts", false],
    ["rust", "deny.toml", true],
    ["kotlin", "src/a.ts", false],
    ["kotlin", "host/config/detekt/detekt.yml", true],
    ["kotlin", "bun.lock", true]
  ];
  for (const [language, file, expected] of cases) {
    assert.equal(
      affectsLanguage({
        language,
        changedFiles: [file]
      }),
      expected,
      `${language} ${file}`
    );
  }
});
