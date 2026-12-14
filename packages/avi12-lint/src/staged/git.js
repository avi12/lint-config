import { execFileSync } from "node:child_process";

/** Git's output can list every file of a large repository. */
const MAX_OUTPUT_BYTES = 256 * 1024 * 1024;

/**
 * Runs Git in `root` and returns its output; `input` goes to its standard input and `env` adds variables. Throws when
 * Git fails.
 */
export function git({ root, args, input, env }) {
  return execFileSync("git", args, {
    cwd: root,
    encoding: "utf8",
    input,
    env: env
      ? {
          ...process.env,
          ...env
        }
      : process.env,
    maxBuffer: MAX_OUTPUT_BYTES
  });
}

/** Runs Git in `root` and returns its raw output, with its error output dropped. Throws when Git fails. */
export function gitBytes({ root, args }) {
  return execFileSync("git", args, {
    cwd: root,
    stdio: ["ignore", "pipe", "ignore"],
    maxBuffer: MAX_OUTPUT_BYTES
  });
}
