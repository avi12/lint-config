import { readFileSync, statSync } from "node:fs";
import path from "node:path";

import { shouldRun } from "./svelte-context.js";

const KIT_PACKAGE = "@sveltejs/kit";
const DEFAULT_ROUTES = "src/routes";
const NEXT_VERSION = /^(?:\^|~)?(\d+\.0\.0-next)/u;
const MAJOR_VERSION = /^(?:\^|~)?(\d+)\./u;
const LEADING_SLASH = /^\//u;
const PATH_SEPARATOR = /[/\\]/u;
const PRERELEASE = "1.0.0-next";

const FILE_TYPES = {
  "+page.svelte": "+page.svelte",
  "+page.js": "+page.[js|ts]",
  "+page.ts": "+page.[js|ts]",
  "+page.server.js": "+page.server.[js|ts]",
  "+page.server.ts": "+page.server.[js|ts]",
  "+error.svelte": "+error.svelte",
  "+layout.svelte": "+layout.svelte",
  "+layout.js": "+layout.[js|ts]",
  "+layout.ts": "+layout.[js|ts]",
  "+layout.server.js": "+layout.server.[js|ts]",
  "+layout.server.ts": "+layout.server.[js|ts]",
  "+server.js": "+server.[js|ts]",
  "+server.ts": "+server.[js|ts]"
};

function readPackageJson(directory) {
  const filePath = path.join(directory, "package.json");
  try {
    const data = JSON.parse(readFileSync(filePath, "utf8"));
    return typeof data === "object" && data !== null
      ? {
          ...data,
          filePath
        }
      : null;
  } catch {
    return null;
  }
}

function* ancestorsOf(filePath) {
  let directory = path.dirname(path.resolve(filePath));
  let previous = "";
  while (directory !== previous) {
    yield directory;
    previous = directory;
    directory = path.resolve(directory, "..");
  }
}

function packageJsonsOf(filePath) {
  const packageJsons = [];
  for (const directory of ancestorsOf(filePath)) {
    const data = readPackageJson(directory);
    if (data) {
      packageJsons.push(data);
    }
  }

  return packageJsons;
}

function installedKitOf(filePath) {
  for (const directory of ancestorsOf(filePath)) {
    const packagePath = path.join(directory, "node_modules", KIT_PACKAGE);
    try {
      if (statSync(packagePath).isDirectory()) {
        return packagePath;
      }
    } catch {
      continue;
    }
  }

  return null;
}

function majorOf(version) {
  const isPrerelease = NEXT_VERSION.exec(version)?.[1] === PRERELEASE;
  return isPrerelease ? PRERELEASE : (MAJOR_VERSION.exec(version)?.[1] ?? null);
}

function installedKitVersionOf(filePath) {
  const kitPath = installedKitOf(filePath);
  if (!kitPath) {
    return null;
  }

  try {
    return majorOf(JSON.parse(readFileSync(path.join(kitPath, "package.json"), "utf8")).version);
  } catch {
    return null;
  }
}

function declaredKitVersionOf(packageJsons) {
  if (packageJsons[0]?.name === "eslint-plugin-svelte") {
    return "2";
  }

  for (const packageJson of packageJsons) {
    const version = packageJson.dependencies?.[KIT_PACKAGE] ?? packageJson.devDependencies?.[KIT_PACKAGE];
    const major = typeof version === "string" ? majorOf(version) : null;
    if (major != null) {
      return major;
    }
  }

  return null;
}

const kitContexts = new Map();

/** eslint-plugin-svelte's SvelteKit detection: the kit major in use and which route file this is */
export function getSvelteKitContext(context) {
  const { filename } = context;
  if (kitContexts.has(filename)) {
    return kitContexts.get(filename);
  }

  const packageJsons = packageJsonsOf(filename);
  const svelteKitVersion = installedKitVersionOf(filename) ?? declaredKitVersionOf(packageJsons);
  const routes =
    (
      context.settings?.svelte?.kit?.files?.routes ??
      context.sourceCode.parserServices.svelteParseContext?.svelteConfig?.kit?.files?.routes
    )?.replace(LEADING_SLASH, "") ?? DEFAULT_ROUTES;
  const rootPackageJson = packageJsons[0]?.filePath;
  const projectRoot = rootPackageJson ? path.dirname(path.resolve(rootPackageJson)) : "";
  const isRoute = svelteKitVersion != null && filename.startsWith(path.join(projectRoot, routes));
  const svelteKitContext = {
    svelteKitVersion,
    svelteKitFileType: isRoute ? (FILE_TYPES[filename.split(PATH_SEPARATOR).pop()] ?? null) : null
  };
  kitContexts.set(filename, svelteKitContext);
  return svelteKitContext;
}

function satisfies({ actual, expected }) {
  return !expected?.length || expected.includes(actual);
}

/** `shouldRun` that also honours the `svelteKitVersions` and `svelteKitFileTypes` conditions */
export function shouldRunInKit({ context, conditions }) {
  if (!conditions?.length) {
    return true;
  }

  const { svelteKitVersion, svelteKitFileType } = getSvelteKitContext(context);
  return conditions.some(
    condition =>
      shouldRun({
        context,
        conditions: [condition]
      }) &&
      satisfies({
        actual: svelteKitVersion,
        expected: condition.svelteKitVersions
      }) &&
      satisfies({
        actual: svelteKitFileType,
        expected: condition.svelteKitFileTypes
      })
  );
}
