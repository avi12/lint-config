import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";

import { spawnCommand } from "lint-config/avi12-lint/spawn-command";

const BIN = path.join(import.meta.dirname, "..", "packages", "avi12-lint", "bin", "avi12-lint.js");
const IS_WINDOWS = process.platform === "win32";
const WINDOWS_ENV = {
  Path: "C:\\a b;C:\\c",
  PATHEXT: ".EXE;.CMD",
  ComSpec: "cmd.exe"
};
const TRICKY_ARGUMENTS = [
  "plain",
  "with space",
  "",
  "a&b|c<d>e",
  "!**/{a,b}/*.svelte",
  "routes/[id]/(group)/+page.svelte",
  "100%",
  "%PATH%",
  "with space %PATH% & more",
  'say "hi" & go',
  '"%PATH%"',
  "caret^caret ^",
  "comma,semi;equals=",
  "C:\\folder with space\\",
  "a'b`c$HOME",
  "עברית"
];
const ECHO_SCRIPT = "process.stdout.write(JSON.stringify(process.argv.slice(2)))";

/** Runs `use` in a folder whose name holds a space and characters that shells treat as their own. */
function withFolder(use) {
  const root = mkdtempSync(path.join(tmpdir(), "spawn & (command) %PATH% "));
  try {
    return use(root);
  } finally {
    rmSync(root, {
      recursive: true,
      force: true
    });
  }
}

function writeLauncher({ folder, name, script }) {
  mkdirSync(folder, { recursive: true });
  const file = path.join(folder, `${name}.js`);
  writeFileSync(file, script);

  if (IS_WINDOWS) {
    writeFileSync(
      path.join(folder, `${name}.cmd`),
      `@IF EXIST "%~dp0\\no.exe" (\r\n  "%~dp0\\no.exe" %*\r\n) ELSE (\r\n  "${process.execPath}" "%~dp0\\${name}.js" %*\r\n)\r\n`
    );
    return;
  }

  const launcher = path.join(folder, name);
  writeFileSync(launcher, `#!/bin/sh\nexec "${process.execPath}" "$(dirname "$0")/${name}.js" "$@"\n`);
  chmodSync(launcher, 0o755);
}

function pathKey() {
  return Object.keys(process.env).find(name => name.toUpperCase() === "PATH");
}

function run({ command, env }) {
  const { program, args, options } = spawnCommand({
    command,
    env,
    platform: process.platform,
    hasFile: existsSync
  });
  return spawnSync(program, args, {
    ...options,
    env,
    encoding: "utf8"
  });
}

test("a program is started directly, a Windows launcher through cmd", () => {
  const command = ["tool", "a b"];
  const direct = {
    args: ["a b"],
    options: {}
  };
  const verbatim = { windowsVerbatimArguments: true };
  function planOf({ files, platform = "win32" }) {
    return spawnCommand({
      command,
      env: WINDOWS_ENV,
      platform,
      hasFile: file => files.includes(file)
    });
  }
  assert.deepEqual(
    planOf({
      files: [],
      platform: "linux"
    }),
    {
      program: "tool",
      ...direct
    }
  );
  assert.deepEqual(planOf({ files: ["C:\\c\\tool.exe", "C:\\c\\tool.cmd"] }), {
    program: "C:\\c\\tool.exe",
    ...direct
  });
  assert.deepEqual(planOf({ files: ["C:\\a b\\tool.cmd", "C:\\c\\tool.exe"] }), {
    program: "cmd.exe",
    args: ["/d", "/s", "/c", '""C:\\a b\\tool.cmd" "a b""'],
    options: verbatim
  });
  assert.deepEqual(planOf({ files: [] }), {
    program: "tool",
    ...direct
  });
});

test("a launcher and a program in an oddly named folder get every argument unchanged", () => {
  withFolder(root => {
    writeLauncher({
      folder: root,
      name: "echo-args",
      script: ECHO_SCRIPT
    });
    const env = {
      ...process.env,
      [pathKey()]: [root, process.env[pathKey()]].join(path.delimiter)
    };
    const launched = run({
      command: ["echo-args", ...TRICKY_ARGUMENTS],
      env
    });
    assert.deepEqual(JSON.parse(launched.stdout), TRICKY_ARGUMENTS, launched.stderr);
    const direct = run({
      command: [process.execPath, path.join(root, "echo-args.js"), ...TRICKY_ARGUMENTS],
      env
    });
    assert.deepEqual(JSON.parse(direct.stdout), TRICKY_ARGUMENTS, direct.stderr);
  });
});

function lint({ root, env = process.env }) {
  writeFileSync(path.join(root, ".oxlintrc.json"), "{}");
  return spawnSync(process.execPath, [BIN], {
    cwd: root,
    env,
    encoding: "utf8"
  });
}

test("a run starts a local launcher without a deprecation warning", () => {
  withFolder(root => {
    const folder = path.join(root, "node_modules", ".bin");
    // The template check runs beside oxlint, and a machine whose PATH has no copy of it must not fail the run
    for (const name of ["oxlint", "avi12-template-lint"]) {
      writeLauncher({
        folder,
        name,
        script: ECHO_SCRIPT
      });
    }
    const { stdout, stderr, status } = lint({ root });
    assert.match(stdout, /\["--disable-nested-config"\]/);
    assert.doesNotMatch(stderr, /DEP0190|DeprecationWarning/);
    assert.equal(status, 0, stdout + stderr);
  });
});

function gitFolder() {
  return process.env[pathKey()]
    .split(path.delimiter)
    .find(folder => existsSync(path.join(folder, IS_WINDOWS ? "git.exe" : "git")));
}

test("a file that is no program fails the run and is named", { skip: !IS_WINDOWS && "Windows alone" }, () => {
  withFolder(root => {
    const folder = path.join(root, "node_modules", ".bin");
    mkdirSync(folder, { recursive: true });
    writeFileSync(path.join(folder, "oxlint.exe"), "not a program");
    const { stdout, stderr, status } = lint({ root });
    assert.match(stdout, /oxlint\.exe could not run/, stderr);
    assert.equal(stderr.includes("Error:"), false, stderr);
    assert.equal(status, 1);
  });
});

test("a tool that is not there fails the run and is named", () => {
  withFolder(root => {
    const { stdout, stderr, status } = lint({
      root,
      env: {
        ...process.env,
        [pathKey()]: gitFolder()
      }
    });
    assert.match(stdout, /oxlint could not run/, stderr);
    assert.equal(status, 1);
  });
});
