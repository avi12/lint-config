import assert from "node:assert/strict";
import { execFile, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";

import { crateDigest, kotlinBinary, prepareKotlinBinary } from "lint-config/avi12-lint/kotlin-build";

const MODULE = path.join(import.meta.dirname, "..", "packages", "avi12-lint", "src", "kotlin-build.js");
const hasCargo = spawnSync("cargo", ["--version"]).status === 0;
const CARGO_TEST = { skip: hasCargo ? false : "cargo is not installed" };
/** The date some package managers give every file they unpack. */
const PACKED_AT = new Date("1985-10-26T08:15:00Z");

function writeSource({ crate, answer }) {
  const main = path.join(crate, "src", "main.rs");
  writeFileSync(main, `fn main() {\n    print!("${answer}");\n}\n`);
  utimesSync(main, PACKED_AT, PACKED_AT);
}

async function withCrate(use) {
  const root = mkdtempSync(path.join(tmpdir(), "kotlin build "));
  const crate = path.join(root, "crate");
  try {
    mkdirSync(path.join(crate, "src"), { recursive: true });
    writeFileSync(
      path.join(crate, "Cargo.toml"),
      '[package]\nname = "kotlin-lint"\nversion = "0.1.0"\nedition = "2021"\n\n[workspace]\n'
    );
    writeFileSync(
      path.join(crate, "Cargo.lock"),
      'version = 4\n\n[[package]]\nname = "kotlin-lint"\nversion = "0.1.0"\n'
    );
    writeSource({
      crate,
      answer: "one"
    });
    await use(crate);
  } finally {
    rmSync(root, {
      recursive: true,
      force: true,
      maxRetries: 5
    });
  }
}

function answerOf(binary) {
  return spawnSync(binary, { encoding: "utf8" }).stdout;
}

function buildFolders(crate) {
  return readdirSync(path.join(crate, "target")).filter(name => name.startsWith("lint-"));
}

test("the binary's folder is named after the sources of the first crate that exists", () => {
  function locate(crates) {
    return kotlinBinary({
      crateDirectories: ["a/crate", "b/crate"],
      hasFile: file => crates.map(crate => path.join(crate, "Cargo.toml")).includes(file),
      digestOf: crate => `of-${crate[0]}`,
      platform: "win32"
    });
  }
  assert.equal(locate(["b/crate"]).binary, path.join("b/crate", "target", "lint-of-b", "kotlin-lint.exe"));
  assert.equal(locate(["a/crate", "b/crate"]).crate, "a/crate");
  assert.deepEqual(locate([]), {});
  assert.deepEqual(prepareKotlinBinary({ crateDirectories: ["no/crate"] }), { isMissing: true });
});

test("the digest follows the content and names of the sources, not file times or other files", async () => {
  await withCrate(crate => {
    const digest = crateDigest(crate);
    const main = path.join(crate, "src", "main.rs");
    utimesSync(main, new Date(), new Date());
    writeFileSync(path.join(crate, "APPROX.md"), "docs");
    assert.equal(crateDigest(crate), digest);
    writeFileSync(path.join(crate, "src", "extra.rs"), "");
    assert.notEqual(crateDigest(crate), digest);
    rmSync(path.join(crate, "src", "extra.rs"));
    writeFileSync(path.join(crate, "Cargo.lock"), "");
    assert.notEqual(crateDigest(crate), digest);
  });
});

test("changed sources with old file times are rebuilt, unchanged ones start no cargo", CARGO_TEST, async () => {
  await withCrate(crate => {
    const first = prepareKotlinBinary({ crateDirectories: [crate] });
    assert.equal(answerOf(first.binary), "one", first.error);
    writeSource({
      crate,
      answer: "two"
    });
    const second = prepareKotlinBinary({ crateDirectories: [crate] });
    assert.equal(answerOf(second.binary), "two", second.error);
    assert.equal(existsSync(first.binary), false);
    assert.equal(buildFolders(crate).length, 1);

    const pathKey = Object.keys(process.env).find(name => name.toUpperCase() === "PATH");
    const searchPath = process.env[pathKey];
    process.env[pathKey] = "";
    try {
      assert.deepEqual(prepareKotlinBinary({ crateDirectories: [crate] }), second);
      writeSource({
        crate,
        answer: "three"
      });
      const withoutCargo = prepareKotlinBinary({ crateDirectories: [crate] });
      assert.equal(withoutCargo.binary, undefined);
      assert.match(withoutCargo.error, /cargo/);
      assert.equal(withoutCargo.isBlocked, undefined);
    } finally {
      process.env[pathKey] = searchPath;
    }
  });
});

test("a lock file that Cargo writes while it builds does not make the next run build again", CARGO_TEST, async () => {
  await withCrate(crate => {
    rmSync(path.join(crate, "Cargo.lock"));
    const { binary, error } = prepareKotlinBinary({ crateDirectories: [crate] });
    assert.equal(answerOf(binary), "one", error);
    assert.equal(path.basename(path.dirname(binary)), `lint-${crateDigest(crate)}`);
    assert.equal(buildFolders(crate).length, 1);
  });
});

test("sources edited while they build are built again, never kept under the old digest", CARGO_TEST, async () => {
  await withCrate(crate => {
    const main = path.join(crate, "src", "main.rs");
    writeFileSync(
      path.join(crate, "build.rs"),
      `fn main() {
    let edited = include_str!("src/main.rs").replace("one", "two");
    std::fs::write(${JSON.stringify(main)}, edited).unwrap();
}
`
    );
    const { binary, error } = prepareKotlinBinary({ crateDirectories: [crate] });
    assert.equal(answerOf(binary), "two", error);
    assert.equal(path.basename(path.dirname(binary)), `lint-${crateDigest(crate)}`);
  });
});

test("a build target set for the project does not hide the binary", CARGO_TEST, async () => {
  const [, host] = /^host: (.+)$/m.exec(spawnSync("rustc", ["-vV"], { encoding: "utf8" }).stdout);
  process.env.CARGO_BUILD_TARGET = host;
  try {
    await withCrate(crate => {
      const { binary, error } = prepareKotlinBinary({ crateDirectories: [crate] });
      assert.equal(answerOf(binary), "one", error);
    });
  } finally {
    delete process.env.CARGO_BUILD_TARGET;
  }
});

test("a build that fails blocks the run and gives the compiler's error", CARGO_TEST, async () => {
  await withCrate(crate => {
    writeFileSync(path.join(crate, "src", "main.rs"), "fn main() { missing(); }\n");
    const { binary, error, isBlocked } = prepareKotlinBinary({ crateDirectories: [crate] });
    assert.equal(binary, undefined);
    assert.match(error, /^error/);
    assert.equal(isBlocked, true);
  });
});

test("runs that start at once share one good build", CARGO_TEST, async () => {
  await withCrate(async crate => {
    const script = `import { prepareKotlinBinary } from ${JSON.stringify(pathToFileURL(MODULE).href)};
console.log(JSON.stringify(prepareKotlinBinary({ crateDirectories: [${JSON.stringify(crate)}] })));`;
    const runs = await Promise.all(
      Array.from({ length: 12 }, () => promisify(execFile)(process.execPath, ["--input-type=module", "--eval", script]))
    );
    const binaries = runs.map(({ stdout }) => JSON.parse(stdout).binary);
    assert.equal(new Set(binaries).size, 1);
    assert.equal(answerOf(binaries[0]), "one");
    assert.deepEqual(
      readdirSync(path.dirname(binaries[0])).filter(name => /\.\d+$/.test(name)),
      []
    );
    // Cargo's intermediate files are some hundred megabytes: nothing but the binary stays in an installed module
    assert.deepEqual(readdirSync(path.dirname(binaries[0])), [path.basename(binaries[0])]);
    assert.deepEqual(
      readdirSync(path.dirname(path.dirname(binaries[0]))).filter(name => name.endsWith(".work")),
      []
    );
  });
});
