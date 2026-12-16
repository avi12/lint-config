import { VERSION } from "svelte/compiler";

const LEGACY_MAJORS = new Set(["3", "4"]);
const MAJOR_VERSION = /^(?:\^|~)?(\d+)\./u;

export const SvelteFileType = Object.freeze({
  COMPONENT: ".svelte",
  MODULE: ".svelte.[js|ts]"
});

/** The installed Svelte major, as eslint-plugin-svelte names it: `3/4`, `5`, ... */
function svelteVersionOf(version) {
  const major = MAJOR_VERSION.exec(version)?.[1];
  if (!major) {
    return null;
  }

  return LEGACY_MAJORS.has(major) ? "3/4" : major;
}

const SVELTE_VERSION = svelteVersionOf(VERSION);

function fileTypeOf(filename) {
  if (filename.endsWith(".svelte")) {
    return SvelteFileType.COMPONENT;
  }

  const isModule = filename.endsWith(".svelte.js") || filename.endsWith(".svelte.ts");
  return isModule ? SvelteFileType.MODULE : null;
}

const contexts = new WeakMap();

/**
 * eslint-plugin-svelte's `getSvelteContext`, without SvelteKit detection (no ported rule is conditioned on it), cached
 * per parse rather than per path so a fix pass or a second text for the same path is read afresh
 */
export function getSvelteContext(context) {
  const { filename, sourceCode } = context;
  if (contexts.has(sourceCode)) {
    return contexts.get(sourceCode);
  }

  const fileType = fileTypeOf(filename);
  const isLegacy = SVELTE_VERSION === "3/4";
  let svelteContext = {
    svelteVersion: SVELTE_VERSION,
    svelteFileType: fileType,
    runes: null
  };
  if (SVELTE_VERSION === null) {
    svelteContext = {
      svelteVersion: null,
      svelteFileType: null,
      runes: null
    };
  } else if (isLegacy) {
    svelteContext.svelteFileType = fileType === SvelteFileType.COMPONENT ? fileType : null;
  } else if (fileType !== null) {
    svelteContext.runes = sourceCode.parserServices.svelteParseContext?.runes ?? "undetermined";
  }

  contexts.set(sourceCode, svelteContext);
  return svelteContext;
}

function doesNotSatisfy({ actual, expected }) {
  return Boolean(expected?.length) && !expected.includes(actual);
}

/** Whether a rule's `meta.conditions` let it run on this file, as eslint-plugin-svelte's `createRule` decides */
export function shouldRun({ context, conditions }) {
  if (!conditions?.length) {
    return true;
  }

  const svelteContext = getSvelteContext(context);
  return conditions.some(
    condition =>
      !doesNotSatisfy({
        actual: svelteContext.svelteVersion,
        expected: condition.svelteVersions
      }) &&
      !doesNotSatisfy({
        actual: svelteContext.svelteFileType,
        expected: condition.svelteFileTypes
      }) &&
      !doesNotSatisfy({
        actual: svelteContext.runes,
        expected: condition.runes
      })
  );
}
