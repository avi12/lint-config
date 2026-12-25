import path from "node:path";

const DEFAULT_EXTENSIONS = ".COM;.EXE;.BAT;.CMD";
const BATCH_FILE = /\.(?:cmd|bat)$/i;
const PLAIN_ARGUMENT = /^[\w./:\\=@+-]+$/;
const COMMAND_META = /[()[\]%!^"<>&|;, *?]/g;

function readVariable({ env, name }) {
  const key = Object.keys(env).find(candidate => candidate.toUpperCase() === name);
  return key && env[key];
}

/** The file Windows would start for `program`: `PATHEXT` in every `PATH` folder, or `undefined`. */
function locateProgram({ program, env, hasFile }) {
  const extensions = (
    readVariable({
      env,
      name: "PATHEXT"
    }) || DEFAULT_EXTENSIONS
  )
    .split(";")
    .filter(Boolean)
    .map(extension => extension.toLowerCase());
  const isExtensionGiven = extensions.includes(path.win32.extname(program).toLowerCase());
  const names = [...(isExtensionGiven ? [program] : []), ...extensions.map(extension => `${program}${extension}`)];
  const hasFolder = /[\\/]/.test(program);
  if (hasFolder) {
    return names.find(hasFile);
  }

  const folders = (
    readVariable({
      env,
      name: "PATH"
    }) ?? ""
  )
    .split(";")
    .map(folder => folder.replaceAll('"', ""))
    .filter(Boolean);
  return folders.flatMap(folder => names.map(name => path.win32.join(folder, name))).find(hasFile);
}

/**
 * One argument on a `cmd` line that the program will read back unchanged. Quotes protect all but `%` and `"`; an
 * argument with one of those is escaped with carets, once per `passes`, the times `cmd` parses it.
 */
function quoteForCmd({ argument, passes }) {
  if (PLAIN_ARGUMENT.test(argument)) {
    return argument;
  }

  const quoted = `"${argument.replace(/(\\*)"/g, '$1$1\\"').replace(/(\\+)$/, "$1$1")}"`;
  if (!/[%"]/.test(argument)) {
    return quoted;
  }

  let escaped = quoted;
  for (let pass = 0; pass < passes; pass += 1) {
    escaped = escaped.replace(COMMAND_META, "^$&");
  }

  return escaped;
}

/** The line for `cmd` is quoted here, so Node must not quote it again. */
const VERBATIM_OPTIONS = { windowsVerbatimArguments: true };

/** `cmd` parses a launcher's arguments twice: on its own line, and where the launcher forwards them with `%*`. */
const LAUNCHER_PASSES = 2;

/**
 * How to start `command` (`[program, ...arguments]`) without a shell, as `{ program, args, options }` for `spawn`.
 * Windows cannot start a `.cmd` or `.bat` launcher by itself, so `cmd` gets one line, quoted here; everything else is
 * started directly and gets its arguments as they are. A program that is not found is left to `spawn` to report. Pure.
 */
export function spawnCommand({ command, env, platform, hasFile }) {
  const [program, ...args] = command;
  const located =
    platform === "win32"
      ? locateProgram({
          program,
          env,
          hasFile
        })
      : undefined;
  const isLauncher = located !== undefined && BATCH_FILE.test(located);
  if (!isLauncher) {
    return {
      program: located ?? program,
      args,
      options: {}
    };
  }

  const line = [
    quoteForCmd({
      argument: path.win32.normalize(located),
      passes: 1
    }),
    ...args.map(argument =>
      quoteForCmd({
        argument,
        passes: LAUNCHER_PASSES
      })
    )
  ].join(" ");
  return {
    program:
      readVariable({
        env,
        name: "COMSPEC"
      }) || "cmd.exe",
    args: ["/d", "/s", "/c", `"${line}"`],
    options: VERBATIM_OPTIONS
  };
}
