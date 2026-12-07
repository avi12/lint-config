import path from "node:path";

import { cppSteps } from "./cpp.js";
import { csharpSteps } from "./csharp.js";
import { clampConcurrency, eslintFlags, MIN_CONCURRENCY } from "./eslint-flags.js";
import { kotlinSteps } from "./kotlin.js";
import { ignoredGlobs, isIgnoredPath, LANGUAGE_PATTERNS } from "./languages.js";
import { hasBinary } from "./local-bins.js";
import { rustSteps } from "./rust.js";
import { affectsTypes, isWholeProject, toolFiles } from "./scope.js";
import { isTextChecked as isTextCheckedFile } from "./text-check.js";

const OXLINT_CONFIG = ".oxlintrc.json";
const NESTED_CONFIG_FLAG = "--disable-nested-config";
const OXFMT_CONFIG = ".oxfmtrc.json";
const ESLINT_CONFIGS = ["eslint.config.js", "eslint.config.mjs", "eslint.config.ts"];
const STYLELINT_CONFIGS = [".stylelintrc.json", ".stylelintrc", "stylelint.config.js", "stylelint.config.mjs"];
const STYLE_GLOB = "**/*.{css,svelte,vue,html}";
const BIN_DIRECTORY = "node_modules/.bin";
const TSRS_BINARY = `${BIN_DIRECTORY}/tsrs`;
const TSRS_LINT_BINARY = `${BIN_DIRECTORY}/tsrs-lint`;
const OXFMT_BINARY = `${BIN_DIRECTORY}/oxfmt`;
const FALLOW_NODE_OPTIONS = "--max-old-space-size=4096";
const FALLOW_BINARY = `${BIN_DIRECTORY}/fallow`;
const AST_GREP_BINARY = `${BIN_DIRECTORY}/ast-grep`;
const AST_GREP_PACK = "node_modules/lint-config/packages/ast-grep-rules";
const TEXT_CHECK_BINARY = `${BIN_DIRECTORY}/avi12-lint`;
const TEXT_CHECK_COMMAND = ["avi12-lint", "text-check"];
const WINDOWS_LAUNCHER_EXTENSION = ".CMD";
const WINDOWS_EXECUTABLE_EXTENSION = ".exe";
const IGNORE_FILES = [".gitignore", ".prettierignore"];
const SCRIPT_PATTERN = /\.(?:[cm]?[jt]s|svelte|vue)$/;
const SVELTE_PATTERN = /\.svelte(?:\.[cm]?[jt]s)?$/;
const VUE_PATTERN = /[.]vue$/;
const FORMAT_PATTERN = /\.(?:[cm]?[jt]sx?|jsonc?|json5|md|mdx|svelte|vue|css|scss|less|html|ya?ml|toml)$/;
const STYLE_PATTERN = /\.(?:css|svelte|vue|html)$/;

/**
 * Builds the ordered list of steps to run in a repo: a tool is planned only when its config file or binary exists.
 * Each step is `{ name, command, env, isParallel }`; the parallel steps run together, ESLint first because it is
 * the one that peaks in memory, and the rest start beside it. Fixing is never parallel, since fixers must not
 * race on the same file, and oxlint fixes twice around oxfmt because one pass leaves fixes that overlap; oxfmt runs
 * last so the final oxlint pass leaves no odd indentation or trailing spaces, and fix mode plans oxfmt when only its
 * binary is installed.
 * ESLint is the Svelte and Vue layers only: it is planned when it has a config and `hasSvelte` or `hasVue` (the repo holds Svelte
 * or Vue files) is true, and it is given those template files alone.
 * oxfmt is given the consumer's `.gitignore` and `.prettierignore` plus `oxfmtIgnores` (globs, the preset's default
 * ignore set), because oxfmt has no `extends` and a copied config cannot inherit them.
 * `isFix` turns the checkers into fixers; `concurrency` reaches ESLint clamped to 1-4 (2 when absent).
 * `changedFiles`, when given, narrows oxlint, ESLint, stylelint and oxfmt to those files (a tool with no
 * matching file is skipped) and drops ESLint to concurrency 1 unless `concurrency` says otherwise; a changed lock
 * file or tool config widens that tool to the whole project (`scope.js`). tsrs checks the whole project, and is
 * skipped when neither `changedFiles` nor `removedFiles` holds a type input. With `isStaged`, type-aware oxlint
 * also checks the whole project, without fixing. fallow has no file list: it is planned only with `fallowBase` (a git ref), through its
 * own changed-files mode `fallow audit --base <ref>`, so a staged run, which has no base, leaves it out.
 * `kotlin` (`{ java, tools, presetDirectory, consumerDetekt }`, see `kotlinSteps`) adds the ktlint and detekt steps; the
 * runner passes it only when Java and the jars are ready.
 * `rust` (`{ roots, tools, env, cwd }`, see `rustSteps`) adds the cargo fmt, clippy, machete and deny steps.
 * `cpp` (`{ files, local, tools, env, cwd }`, see `cppSteps`) adds the clang-format step and the clang-tidy step.
 * `csharp` (`{ targets, tools, env, cwd }`, see `csharpSteps`) adds the dotnet format and dotnet build steps.
 * fallow gets `NODE_OPTIONS` capping the Node heap at 4 GB, since a dirty tree once ran it to 38 GB. Pure, so it is
 * testable.
 */
export function plan({
  hasFile,
  hasSvelte = false,
  hasVue = false,
  isFix = false,
  concurrency,
  changedFiles,
  removedFiles = [],
  isStaged = false,
  oxfmtIgnores = [],
  fallowBase,
  isFallowFull = false,
  isNestedConfigAllowed = false,
  languages = [],
  astGrepExemptions,
  kotlin,
  rust,
  cpp,
  csharp,
  platform = "linux"
}) {
  function hasAny(names) {
    return names.some(hasFile);
  }
  function only({ tool, pattern }) {
    return toolFiles({
      tool,
      changedFiles
    })?.filter(file => pattern.test(file));
  }
  function isSkipped(files) {
    return files?.length === 0;
  }
  const isParallel = !isFix;
  function splitOf({ head, files, tail = [] }) {
    return files
      ? {
          head,
          files,
          tail
        }
      : undefined;
  }
  const scripts = only({
    tool: "oxlint",
    pattern: SCRIPT_PATTERN
  });
  const svelteFiles = toolFiles({
    tool: "eslint",
    changedFiles
  })?.filter(file => SVELTE_PATTERN.test(file) || VUE_PATTERN.test(file));
  const styles = only({
    tool: "stylelint",
    pattern: STYLE_PATTERN
  });
  const formattable = only({
    tool: "oxfmt",
    pattern: FORMAT_PATTERN
  });
  const steps = [];
  const isEslintPlanned = hasAny(ESLINT_CONFIGS) && (hasSvelte || hasVue) && !isSkipped(svelteFiles);
  if (isEslintPlanned) {
    const requested = concurrency ?? (changedFiles ? MIN_CONCURRENCY : undefined);
    steps.push({
      name: "eslint",
      command: [
        "eslint",
        ...eslintFlags(clampConcurrency(requested)),
        ...(isFix ? ["--fix"] : []),
        ...(svelteFiles ?? [])
      ],
      split: splitOf({
        head: ["eslint", ...eslintFlags(clampConcurrency(requested)), ...(isFix ? ["--fix"] : [])],
        files: svelteFiles
      }),
      env: {},
      isParallel
    });
  }

  const isOxlintPlanned = hasFile(OXLINT_CONFIG) && !isSkipped(scripts);
  const isTypeAware = hasBinary({
    hasFile,
    file: TSRS_LINT_BINARY
  });
  const hasExecutable = hasFile(`${TSRS_LINT_BINARY}${WINDOWS_EXECUTABLE_EXTENSION}`);
  const windowsExtension = hasExecutable ? WINDOWS_EXECUTABLE_EXTENSION : WINDOWS_LAUNCHER_EXTENSION;
  const extension = platform === "win32" ? windowsExtension : "";
  const oxlintFlags = [
    ...(isTypeAware ? ["--type-aware"] : []),
    ...(isNestedConfigAllowed ? [] : [NESTED_CONFIG_FLAG]),
    ...(isFix ? ["--fix"] : [])
  ];
  const oxlintStep = {
    name: "oxlint",
    command: ["oxlint", ...oxlintFlags, ...(scripts ?? [])],
    split: splitOf({
      head: ["oxlint", ...oxlintFlags],
      files: scripts
    }),
    env: isTypeAware ? { OXLINT_TSGOLINT_PATH: `${TSRS_LINT_BINARY}${extension}` } : {},
    isParallel
  };
  if (isOxlintPlanned) {
    steps.push(oxlintStep);
  }

  // Type-aware findings can sit in a file nobody staged. This pass reads the whole project and never fixes, so a
  // staged fix run still leaves unstaged files alone
  const isProjectPassPlanned =
    isStaged &&
    isTypeAware &&
    hasFile(OXLINT_CONFIG) &&
    !isWholeProject({
      tool: "oxlint",
      changedFiles
    }) &&
    [...(changedFiles ?? []), ...removedFiles].some(file => SCRIPT_PATTERN.test(file));
  if (isProjectPassPlanned) {
    steps.push({
      ...oxlintStep,
      name: "oxlint (types, whole project)",
      command: ["oxlint", ...oxlintFlags.filter(flag => flag !== "--fix")],
      split: undefined
    });
  }

  const isTsrsPlanned =
    hasBinary({
      hasFile,
      file: TSRS_BINARY
    }) &&
    affectsTypes({
      changedFiles,
      removedFiles
    });
  if (isTsrsPlanned) {
    steps.push({
      name: "tsrs",
      command: ["tsrs", "--noEmit"],
      env: {},
      isParallel
    });
  }

  const isStylelintPlanned = hasAny(STYLELINT_CONFIGS) && !isSkipped(styles);
  if (isStylelintPlanned) {
    steps.push({
      name: "stylelint",
      command: ["stylelint", ...(styles ?? [STYLE_GLOB]), ...(isFix ? ["--fix"] : [])],
      split: splitOf({
        head: ["stylelint"],
        files: styles,
        tail: isFix ? ["--fix"] : []
      }),
      env: {},
      isParallel
    });
  }

  const isOxfmtPlanned =
    (hasFile(OXFMT_CONFIG) ||
      (isFix &&
        hasBinary({
          hasFile,
          file: OXFMT_BINARY
        }))) &&
    !isSkipped(formattable);
  const oxfmtExcludes = oxfmtIgnores.map(glob => `"!${glob}"`);
  let oxfmtTargets = oxfmtIgnores.length > 0 ? [...oxfmtExcludes, "."] : [];
  if (formattable) {
    oxfmtTargets = [...formattable, ...oxfmtExcludes];
  }

  const oxfmtStep = {
    name: "oxfmt",
    command: [
      "oxfmt",
      ...(isFix ? [] : ["--check"]),
      "--no-error-on-unmatched-pattern",
      ...IGNORE_FILES.filter(hasFile).flatMap(file => ["--ignore-path", file]),
      ...oxfmtTargets
    ],
    split: splitOf({
      head: [
        "oxfmt",
        ...(isFix ? [] : ["--check"]),
        "--no-error-on-unmatched-pattern",
        ...IGNORE_FILES.filter(hasFile).flatMap(file => ["--ignore-path", file])
      ],
      files: formattable,
      tail: oxfmtExcludes
    }),
    env: {},
    isParallel
  };
  if (isOxfmtPlanned) {
    steps.push(oxfmtStep);
  }

  const isSecondOxlintPassPlanned = isFix && isOxlintPlanned && isOxfmtPlanned;
  if (isSecondOxlintPassPlanned) {
    steps.push(oxlintStep, oxfmtStep);
  }

  const isFallowPlanned =
    fallowBase !== undefined &&
    changedFiles &&
    hasBinary({
      hasFile,
      file: FALLOW_BINARY
    });
  if (isFallowPlanned) {
    steps.push({
      name: "fallow",
      command: ["fallow", "audit", "--base", fallowBase],
      env: {
        NODE_OPTIONS: FALLOW_NODE_OPTIONS
      },
      isGuarded: true,
      isParallel
    });
  }

  const isFullFallowPlanned =
    isFallowFull &&
    !isFallowPlanned &&
    !changedFiles &&
    hasBinary({
      hasFile,
      file: FALLOW_BINARY
    });
  if (isFullFallowPlanned) {
    steps.push({
      name: "fallow",
      command: ["fallow"],
      env: {
        NODE_OPTIONS: FALLOW_NODE_OPTIONS
      },
      isGuarded: true,
      isParallel
    });
  }

  steps.push(
    ...languageSteps({
      hasFile,
      languages,
      changedFiles,
      isParallel,
      exemptions: {
        csharp: astGrepExemptions
      }
    })
  );

  if (kotlin) {
    steps.push(
      ...kotlinSteps({
        ...kotlin,
        changedFiles: toolFiles({
          tool: "kotlin",
          changedFiles
        }),
        isFix
      })
    );
  }

  if (rust) {
    steps.push(
      ...rustSteps({
        ...rust,
        changedFiles: toolFiles({
          tool: "rust",
          changedFiles: changedFiles && [...changedFiles, ...removedFiles]
        }),
        isFix
      })
    );
  }

  if (cpp) {
    steps.push(
      ...cppSteps({
        ...cpp,
        changedFiles: toolFiles({
          tool: "cpp",
          changedFiles
        }),
        isFix
      })
    );
  }

  if (csharp) {
    steps.push(
      ...csharpSteps({
        ...csharp,
        changedFiles: toolFiles({
          tool: "csharp",
          changedFiles
        }),
        isFix
      })
    );
  }

  return steps;
}

/**
 * One ast-grep run over a language, plus one per exempted glob: the main run skips the exempted files and each of
 * theirs switches off only the rules their exemption names.
 */
function astGrepSteps({ language, config, files, exemptions, isParallel }) {
  const off = exemptions?.off ?? [];
  const scoped = Object.entries(exemptions?.files ?? {});
  const head = ["ast-grep", "scan", "-c", config];
  const excludes = ignoredGlobs().map(glob => `"${glob}"`);
  function isExempt(file) {
    return scoped.some(([glob]) => path.matchesGlob(file, glob));
  }

  const runs = [
    {
      name: `ast-grep ${language}`,
      ids: off,
      files: files?.filter(file => !isExempt(file)),
      globs: [...excludes, ...scoped.map(([glob]) => `"!${glob}"`)]
    },
    ...scoped.map(([glob, ids]) => ({
      name: `ast-grep ${language} ${glob}`,
      ids: [...new Set([...off, ...ids])],
      files: files?.filter(file => path.matchesGlob(file, glob)),
      globs: [`"${glob}"`]
    }))
  ];
  return runs
    .filter(run => run.files?.length !== 0)
    .map(run => {
      const runHead = [...head, ...run.ids.map(id => `--off=${id}`)];
      return {
        name: run.name,
        command: run.files
          ? [...runHead, ...run.files]
          : [...runHead, ...run.globs.flatMap(glob => ["--globs", glob]), "."],
        split: run.files
          ? {
              head: runHead,
              files: run.files,
              tail: []
            }
          : undefined,
        env: {},
        isGuarded: true,
        isParallel,
        family: language
      };
    });
}

/**
 * The steps for the repo's non-TypeScript languages (`languages`, from `detectLanguages`): one `ast-grep <language>`
 * step per language, planned when the `ast-grep` binary and the `lint-config ast-grep-rules` pack are installed, and
 * one `text-check` step (suppress comments and em dashes in any language). With `changedFiles` a step is given
 * that language's changed files outside build, dependency and vendored folders and is skipped when it has none;
 * without them ast-grep walks the project (it honours `.gitignore`) with those folders excluded. Both steps are
 * guarded by the memory and time watchdog.
 */
function languageSteps({ hasFile, languages, changedFiles, isParallel, exemptions }) {
  const steps = [];
  const isAstGrepInstalled = hasBinary({
    hasFile,
    file: AST_GREP_BINARY
  });
  for (const language of languages) {
    const config = `${AST_GREP_PACK}/${language}/sgconfig.yml`;
    const isPackInstalled = hasFile(config);
    const files = toolFiles({
      tool: "astGrep",
      changedFiles
    })?.filter(file => LANGUAGE_PATTERNS[language].test(file) && !isIgnoredPath(file));
    const isSkipped = files?.length === 0;
    if (!isAstGrepInstalled || !isPackInstalled || isSkipped) {
      continue;
    }

    steps.push(
      ...astGrepSteps({
        language,
        config,
        files,
        exemptions: exemptions[language],
        isParallel
      })
    );
  }

  const textFiles = toolFiles({
    tool: "text",
    changedFiles
  })?.filter(file => isTextCheckedFile(file));
  const isWanted =
    languages.length > 0 ||
    hasBinary({
      hasFile,
      file: TEXT_CHECK_BINARY
    });
  if (isWanted && textFiles?.length !== 0) {
    steps.push({
      name: "text-check",
      command: [...TEXT_CHECK_COMMAND, ...(textFiles ?? [])],
      split: textFiles
        ? {
            head: TEXT_CHECK_COMMAND,
            files: textFiles,
            tail: []
          }
        : undefined,
      env: {},
      isGuarded: true,
      isParallel
    });
  }

  return steps;
}

/**
 * What `avi12-lint` says when a repo holds a language whose check cannot run: the `ast-grep` binary or a language's
 * rule pack is missing. Pure; the runner prints each message.
 */
export function languageNotices({ hasFile, languages }) {
  const notices = [];
  const isAstGrepMissing =
    languages.length > 0 &&
    !hasBinary({
      hasFile,
      file: AST_GREP_BINARY
    });
  if (isAstGrepMissing) {
    notices.push(
      "avi12-lint: ast-grep is not installed, so the Rust, C++, C# and Kotlin rules were skipped; add @ast-grep/cli as a devDependency"
    );
  }

  for (const language of languages) {
    const isPackMissing =
      hasBinary({
        hasFile,
        file: AST_GREP_BINARY
      }) && !hasFile(`${AST_GREP_PACK}/${language}/sgconfig.yml`);
    if (isPackMissing) {
      notices.push(`avi12-lint: lint-config ast-grep-rules is not installed, so the ${language} rules were skipped`);
    }
  }

  return notices;
}
