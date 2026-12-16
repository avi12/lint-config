import { LANGUAGE_PATTERNS } from "./languages.js";

/** A changed lock file can bring in another version of a preset or a tool, so every check it feeds runs whole. */
const LOCK_FILE = /(?:^|\/)(?:bun\.lockb?|pnpm-lock\.yaml|package-lock\.json|yarn\.lock)$/;

/** The files that change what a tool says about files nobody touched. */
const TOOL_CONFIGS = {
  oxlint: /(?:^|\/)(?:\.oxlintrc\.json|tsconfig[^/]*\.json)$/,
  "template-lint": /(?:^|\/)(?:\.templatelintrc\.json|svelte\.config\.[cm]?[jt]s|tsconfig[^/]*\.json)$/,
  stylelint: /(?:^|\/)(?:\.stylelintrc(?:\.\w+)?|stylelint\.config\.[cm]?js)$/,
  oxfmt: /(?:^|\/)(?:\.oxfmtrc\.json|\.editorconfig)$/,
  text: /(?:^|\/)avi12-lint\.config\.json$/,
  rust: /(?!)/,
  cpp: /(?:^|\/)(?:CMakeLists\.txt|\.clang-tidy|\.clang-format|avi12-cpp\.local\.json|[^/]+\.vcxproj)$/,
  csharp: /(?:^|\/)(?:\.editorconfig|Directory\.[^/]+\.props|avi12-csharp\.local\.json|[^/]+\.csproj)$/,
  kotlin: /(?:^|\/)(?:\.editorconfig|detekt\.yml)$/
};

/** What a type check reads: sources, and the JSON that configures or is imported by them. */
const TYPE_INPUT = /\.(?:[cm]?[jt]sx?|svelte|vue|json)$/;

const RUST_INPUT = /(?:^|\/)(?:Cargo\.(?:toml|lock)|clippy\.toml|rustfmt\.toml|deny\.toml|avi12-rust\.local\.toml)$/;

/** Whether `tool` must check the whole project: a lock file or the tool's own config is among `changedFiles`. */
export function isWholeProject({ tool, changedFiles }) {
  return Boolean(changedFiles?.some(file => LOCK_FILE.test(file) || TOOL_CONFIGS[tool]?.test(file)));
}

/** `changedFiles` as `tool` should get them: undefined, which means every file, when it must check the whole project. */
export function toolFiles({ tool, changedFiles }) {
  return isWholeProject({
    tool,
    changedFiles
  })
    ? undefined
    : changedFiles;
}

/** Whether a type check can say something new after these files changed or were removed. */
export function affectsTypes({ changedFiles, removedFiles = [] }) {
  return (
    !changedFiles || [...changedFiles, ...removedFiles].some(file => TYPE_INPUT.test(file) || LOCK_FILE.test(file))
  );
}

/** Whether a language's tools need preparing at all: no change that could reach them means no probe and no download. */
export function affectsLanguage({ language, changedFiles, removedFiles = [] }) {
  if (!changedFiles) {
    return true;
  }

  return [...changedFiles, ...removedFiles].some(
    file =>
      LANGUAGE_PATTERNS[language].test(file) ||
      LOCK_FILE.test(file) ||
      TOOL_CONFIGS[language].test(file) ||
      (language === "rust" && RUST_INPUT.test(file))
  );
}
