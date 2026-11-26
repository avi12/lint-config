import path from "node:path";

const WINDOWS_EXECUTABLE_EXTENSION = ".exe";

/** Whether a `node_modules/.bin` entry exists: Bun writes only `<name>.exe` on Windows. Pure. */
export function hasBinary({ hasFile, file }) {
  return hasFile(file) || hasFile(`${file}${WINDOWS_EXECUTABLE_EXTENSION}`);
}

/**
 * The PATH variable with every `node_modules/.bin` from `cwd` upwards in front, so a tool runs the same under any
 * package manager. The variable keeps the name the environment gave it (`Path` on Windows). Pure.
 */
export function pathWithLocalBins({ cwd, env }) {
  const key = Object.keys(env).find(name => name.toUpperCase() === "PATH") ?? "PATH";
  const folders = [];
  let folder = path.resolve(cwd);
  let child;
  while (folder !== child) {
    folders.push(path.join(folder, "node_modules", ".bin"));
    child = folder;
    folder = path.dirname(folder);
  }

  return { [key]: [...folders, env[key]].filter(Boolean).join(path.delimiter) };
}
