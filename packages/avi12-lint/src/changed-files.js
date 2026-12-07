import { execFileSync } from "node:child_process";

const BASE_CANDIDATES = ["origin/main", "main"];
const LIST_FLAGS = ["--name-only", "--diff-filter=ACMR"];

function git(args) {
  return execFileSync("git", args, { encoding: "utf8" }).split("\n").filter(Boolean);
}

/** The merge base of HEAD with `origin/main` or `main`, or `HEAD` when neither exists. */
export function mergeBase() {
  for (const candidate of BASE_CANDIDATES) {
    try {
      return git(["merge-base", "HEAD", candidate])[0];
    } catch {
      continue;
    }
  }

  return "HEAD";
}

/** The files staged for commit that still exist. */
export function stagedFiles() {
  return git(["diff", "--cached", ...LIST_FLAGS]);
}

/** The files a commit removes, a renamed file's old path among them: they change what a type or crate check says. */
export function removedStagedFiles() {
  return git(["diff", "--cached", "--no-renames", "--name-only", "--diff-filter=D"]);
}

/** The files that differ from the merge base with `main`, in the working tree, plus the untracked ones. */
export function changedFiles() {
  const tracked = git(["diff", ...LIST_FLAGS, mergeBase()]);
  const untracked = git(["ls-files", "--others", "--exclude-standard"]);
  return [...new Set([...tracked, ...untracked])];
}
