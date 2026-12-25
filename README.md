# lint-config

Shared lint configuration for avi12's repositories, as one package named
`lint-config` of plain JS, JSON and CSS with no build step
It is consumed straight from GitHub and never published to npm

## Parts

| Folder                          | What it is                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `packages/oxlint-config`        | oxlint preset: correctness, Google style rules, `@/` imports with `../` banned, any lint-disable text is an error, and the former ESLint rules as JS plugins (unused imports, sorting, stylistic layout, the house rules); `library.json` adds the JSDoc and tree-shaking rules for `src/`; `wxt.json` for WXT extensions                                                                                                                        |
| `packages/oxlint-plugin-naming` | `naming/convention` for oxlint's JS plugin API, with `allowedNames` and `fileOverrides` that each carry a reason                                                                                                                                                                                                                                                                                                                                 |
| `packages/oxfmt-config`         | oxfmt preset: formatting and import order                                                                                                                                                                                                                                                                                                                                                                                                        |
| `packages/template-lint`        | the Svelte and Vue template layer oxlint cannot see (its JS plugins get only the `<script>`): an ESLint-compatible engine on the Svelte and Vue parsers running every rule the former ESLint presets enabled, ported and held to ESLint's recorded output; no ESLint anywhere                                                                                                                                                                    |
| `packages/stylelint-config`     | stylelint preset for CSS and Svelte, Vue or HTML style blocks                                                                                                                                                                                                                                                                                                                                                                                    |
| `packages/fallow-config`        | fallow preset for the dead-code audit                                                                                                                                                                                                                                                                                                                                                                                                            |
| `packages/biome-config`         | optional and minimal: only `noFloatingPromises`                                                                                                                                                                                                                                                                                                                                                                                                  |
| `packages/house-rules`          | the rule parity matrix (`rules.json`): each TypeScript house rule and its Rust, C++, C# and Kotlin equivalent; see `docs/non-ts-languages.md`                                                                                                                                                                                                                                                                                                    |
| `packages/ast-grep-rules`       | ast-grep rule packs, one per language (`rust`, `cpp`, `csharp`, `kotlin`): the house rules no linter of those languages has; each rule has a fixture of must-flag and must-not-flag lines                                                                                                                                                                                                                                                        |
| `packages/kotlin-config`        | the Kotlin presets: `.editorconfig` for the ktlint rules and `detekt.yml` for the detekt ones; fixtures of must-flag and must-not-flag files per rule                                                                                                                                                                                                                                                                                            |
| `packages/rust-config`          | the Rust presets: `lints.toml` (every matrix row as a rustc or clippy lint level), `clippy.toml` (thresholds, the short-name idioms, tests may unwrap), `rustfmt.toml` (width 100) and `deny.toml` (advisories, licences, bans, sources); `avi12-lint rust-config` writes them into a repo; fixture crates mark the line each lint must flag                                                                                                     |
| `packages/cpp-config`           | the C++ presets: `format.json` (Google, 80 columns, `InsertBraces`) and `tidy.json` (every matrix row for C++ as clang-tidy checks, the house naming and the thresholds, a reason for each check that is off); `avi12-lint cpp-config` writes `.clang-format` and `.clang-tidy` into a repo; fixtures mark the line each check must flag                                                                                                         |
| `packages/csharp-config`        | the C# presets: `analyzers.json` (Roslynator, Meziantou, StyleCop for two rules, banned API, at pinned versions), `style.json` (the Google layout and the house naming), `diagnostics.json` (a severity per rule, a reason for each rule that is off, the thresholds) and `banned.json`; `avi12-lint csharp-config` writes `.editorconfig`, `Directory.Build.props` and `.avi12-csharp/` into a repo; fixtures mark the line each rule must flag |
| `packages/avi12-lint`           | `avi12-lint` runs the tools one after another; for Rust, C++, C# and Kotlin it runs ast-grep and a text check, for Kotlin also the native `kotlin-lint` (no JVM), for Rust also `cargo fmt`, `clippy`, `machete` and `deny`, for C++ also `clang-format` and a cached, memory-bounded `clang-tidy`, and for C# also `dotnet format` and `dotnet build` with every analyzer warning an error                                                      |

## Install

One package, installed from a tag of this repository

```sh
bun add -d github:avi12/lint-config#v0.16.0
```

It carries the oxlint JS plugins; every tool and framework plugin is an optional
peer, so install the ones the repo uses

| Repo has                     | Also install                                        |
| ---------------------------- | --------------------------------------------------- |
| any TypeScript or JavaScript | `oxlint`, `oxfmt`                                   |
| styles                       | `stylelint`, `stylelint-config-ccb`, `postcss-html` |
| a dead-code audit            | `fallow`                                            |
| `.svelte` files              | `svelte` (template-lint brings its own parsers)     |
| `.vue` files                 | nothing more                                        |
| Rust, C++, C# or Kotlin      | `@ast-grep/cli`                                     |

Bun runs install scripts only for packages it trusts; list the ones that need it
in the consumer's `package.json`, for example
`"trustedDependencies": ["@ast-grep/cli"]`
`trustedDependencies` replaces Bun's default list, so name every package of the
repo that needs its script (`esbuild`, a Git hook manager and so on)

## Use

oxlint, including the naming rule

```json
{
  "extends": [
    "./node_modules/lint-config/packages/oxlint-config/oxlint.json",
    "./node_modules/lint-config/packages/oxlint-plugin-naming/preset.json"
  ],
  "rules": {
    "naming/convention": [
      "error",
      {
        "allowedNames": [{ "reason": "The manifest spells it so", "names": ["manifest_version"] }],
        "fileOverrides": [{ "reason": "Mirrors an external API", "files": ["src/api.ts"] }]
      }
    ]
  }
}
```

- `allowedNames` exempts exact identifiers, `fileOverrides` exempts whole files
- Every entry needs a `reason`; an entry without one makes the rule fail loudly
- `presets` exempts keys that an outside format dictates: `webextension-manifest` (snake_case manifest keys), `webextension-messages` (PascalCase message names), `hook-names` (colon-style names such as `build:publicAssets`), `sveltekit` (`ssr`, `csr`, `prerender` and `trailingSlash`, only in `+page`/`+layout` route files, `.server` ones included)
- Enum-like objects follow the project pattern: in `export const X = { A: "a" } as const` where every value is a string literal, every member must be `UPPER_CASE`; an object of only numbers counts too when it is exported and the file has `type X = typeof X[keyof typeof X]`; the keys of any other object (a numeric config such as `{ min: 0, max: 10 } as const`, a PascalCase lookup) may be camelCase, `UPPER_CASE` or PascalCase
- `allowedPatterns` is the same with your own regex: `[{ "pattern": "^x_", "reason": "vendor keys" }]`

Presets for oxlint: `node_modules/lint-config/packages/oxlint-config/browser.json` adds the browser globals, `node_modules/lint-config/packages/oxlint-config/webextension.json` adds the extension globals (`chrome`, `browser`) on top of it, `node_modules/lint-config/packages/oxlint-config/wxt.json` adds WXT's default exports in `entrypoints/` and in `*.d.ts` on top of that (`wxt.config.ts` is already exempt)

oxlint for a library: extend `node_modules/lint-config/packages/oxlint-config/library.json` instead, which adds JSDoc on the public API and the tree-shaking rules for `src/**/*.ts` and leaves tests out

- `house/positional-parameters` is the "2+ parameters take one destructured object" rule alone, so one override turns it off for code that mirrors a third-party signature:
  `"overrides": [{ "files": ["vendor/**"], "rules": { "house/positional-parameters": "off" } }]`

template-lint, for `.svelte`, `.svelte.ts` and `.vue` files

- `avi12-lint` runs it whenever the repo holds Svelte or Vue files; there is nothing to configure or install
- It runs what needs the template AST: for Svelte, `eslint-plugin-svelte`'s rules as the former preset enabled them, `house/expand-svelte-block`, `house/no-padded-tag` and the ban on a ternary in a template tag; for Vue, `eslint-plugin-vue`'s `flat/recommended` (warnings are errors), `vue/block-order` (script, template, style), `vue/block-lang` (`ts`), `vue/attributes-order`, PascalCase components in templates, `vue/define-macros-order`, `vue/no-v-html`, hyphenated `v-on` events, shorthand `v-bind`, `v-on` and `v-slot`, and `house/no-padded-tag`; plus `unused-imports/no-unused-imports` with the template in view
- An optional `.templatelintrc.json` takes oxlint's shape: `ignorePatterns`, `rules` over the presets and `overrides` of `{ files, rules }`; `avi12-template-lint [--fix] [files]` runs it alone, printing oxlint's line format
- Every rule ships cases whose ESLint results were recorded once (`test/template-lint/record.js`), so the test suite proves the port finding for finding and fix for fix
- Parity with Svelte: a ternary in a template tag (`{{ a ? b : c }}`) is banned, since Svelte bans it too; use `v-if`/`v-else`; a ternary inside a directive value such as `:label="a ? b : c"` stays allowed, as in Svelte attributes
- Unlike `.svelte`, oxfmt formats `.vue` files whole (script, template and style), so every Vue layout rule is off except `vue/html-self-closing`, which oxfmt does not do
- oxlint judges the script of a `.vue` file like a `.ts` file, except unused imports and variables, which template-lint decides with the template in view; the naming plugin treats a `.vue` script like a `.svelte` one
- No `nuxt` naming preset: Nuxt's mandated names (`defineProps`, `definePageMeta`, `pages/[id].vue`) are functions and file names the naming rule does not judge; a Nuxt repo that meets a mandated key adds an `allowedNames` entry with its reason
- stylelint reads the `<style>` of a `.vue` file through `postcss-html`, as for Svelte

Other presets

| Tool      | Config                                                                                               |
| --------- | ---------------------------------------------------------------------------------------------------- |
| stylelint | `.stylelintrc.json`: `{ "extends": ["lint-config/stylelint"] }`                                      |
| fallow    | `.fallowrc.json`: `{ "extends": ["./node_modules/lint-config/packages/fallow-config/fallow.json"] }` |
| oxfmt     | `oxfmt -c node_modules/lint-config/packages/oxfmt-config/oxfmt.json`                                 |
| Biome     | `biome.json`: `{ "extends": ["lint-config/biome"] }`                                                 |

### Rules every consumer meets

- Array types are `T[]` everywhere, including `{ ... }[]`; oxlint's `array-type` is set to `array`, so no tool asks for `Array<{ ... }>`
- A lone comparison against a literal, `null` or `undefined` (`value === null`) stays inline in an `if`; any other comparison or a compound condition goes into a named boolean
- Imports use `@/path` from the project root; a `../` import is an error
  Map the alias in `tsconfig.json` (`"paths": { "@/*": ["./src/*"] }`)
- No disable comments: `eslint-disable`, `oxlint-disable`, `@ts-ignore` and `@ts-nocheck` are errors wherever they appear, and template-lint ignores inline directives in scripts
  Fix the code, or add an `allowedNames` or `fileOverrides` entry with a reason
- Type assertions (`as Type`, `<Type>x`, `x as unknown as T`, `{} as T`) are errors in `.ts`, `.tsx` and the script of `.svelte`, tests included; `as const` and `satisfies` stay allowed; an assertion tells the compiler what it cannot check, so a wrong one fails at runtime instead of in the build; prefer a type guard, a schema (zod) parse, a typed annotation or a narrowing helper; a genuine case goes in an oxlint `overrides` entry that lists the file and turns `typescript/consistent-type-assertions` off, with the reason in the consumer's CLAUDE.md, never an inline disable
- `any` and a bare `@ts-expect-error` are errors in `.ts` and in the script of `.svelte`; oxlint reads both

### The `@/` alias in a repository with several packages

Packages that share one TypeScript program or one Vite build clash on a bare `@/`, since it can point at only one root
Give each package its own `paths` entry and its own Vite alias, with `@` at that package's root; the lint rule is unchanged

```json
{
  "compilerOptions": {
    "paths": { "@/*": ["./src/*"] }
  }
}
```

```ts
import { fileURLToPath } from "node:url";

import { defineConfig } from "vite";

export default defineConfig({
  resolve: {
    alias: { "@": fileURLToPath(new URL("./src", import.meta.url)) }
  }
});
```

Where one program or one build must see several packages, keep `@/` for the package itself and add package-scoped names such as `@shared/` and `@vscode/`, each mapped the same way in `paths` and in `resolve.alias`

## Who owns what

- oxlint: every native rule, plus open-source ESLint plugins loaded through `jsPlugins` (`eslint-plugin-unused-imports`, `eslint-plugin-perfectionist`, `@stylistic/eslint-plugin`, `eslint-plugin-jsdoc`), plus the `house` plugin of this repository; all of it runs on `.ts` and on the script of `.svelte`
- oxfmt: formatting and import order for `.ts`, `.js`, `.json` and the rest it supports
- template-lint: only what needs the Svelte or Vue template AST (`svelte/*`, `vue/*`, `house/expand-svelte-block`, `house/no-padded-tag`, the ban on a ternary in a template tag); oxfmt does not format `.svelte`, so `svelte/indent` and the other Svelte layout rules own the markup
- Biome: optional, only `noFloatingPromises`; leave it out unless you need that one rule
- No tool sees type information except oxlint's type-aware rules; `naming/convention` reads syntax only

| Former ESLint rule                                                                                   | Now                                                                                                                                             |
| ---------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `unused-imports/no-unused-imports`, `perfectionist/*`, `@stylistic/*`                                | the same plugins through oxlint `jsPlugins`                                                                                                     |
| `jsdoc/require-jsdoc`, `require-description`, `no-types`                                             | `eslint-plugin-jsdoc` as `jsdoc-js/*`; oxlint's own `jsdoc` plugin keeps the name `jsdoc`; `check-tag-names` is the native one                  |
| `local/expand-nested-object-expression`, `expand-nested-type-literal`, `multiline-arg-paren-newline` | `house/*` in oxlint (the same rule code)                                                                                                        |
| `no-restricted-syntax` selectors                                                                     | `house/google-syntax`, `house/house-syntax`, `house/positional-parameters`, `house/tree-shaking`; esquery selectors work in an oxlint JS plugin |
| `.forEach` and `.reduce` bans                                                                        | `unicorn/no-array-for-each`, `unicorn/no-array-reduce`                                                                                          |
| the `Reflect` ban                                                                                    | `no-restricted-globals`                                                                                                                         |
| `import-newlines`, the `formatter: "eslint"` layout rules                                            | dropped: oxfmt formats                                                                                                                          |

### Migrating from 0.17.0

- Nothing to change: an upgrade rebuilds the Kotlin linter by itself, and delete a `crates/kotlin-lint/target` of 0.17.0, which holds Cargo's intermediate files nothing reads any more

### Migrating from 0.16.0

- Kotlin is checked by `kotlin-lint`, a Rust program in `crates/kotlin-lint` that replaces ktlint 1.8.0 and detekt 1.23.8 for the house rules: one process for the whole project (each file parsed once, files in parallel), no JVM, under 50 MB on 1,500 files
  - Kotlin needs cargo instead of Java: `avi12-lint` builds the linter with `cargo build --release` when it has no binary for the installed sources; without cargo the Kotlin checks are skipped with a notice, and a build that fails fails the run
  - findings keep the `file:line:column  ktlint/rule  message` and `detekt/Rule` format, and a `.kts` script is held to ktlint's rules alone, as before
  - `--fix` formats only what is safe: trailing spaces, consecutive blank lines and the final newline (raw strings untouched); every other finding is reported, not fixed
  - `packages/kotlin-config/tools.json` and the `lint-config/avi12-lint/kotlin-tools` module are gone; a cached `.verify/kotlin-tools/*.jar` can be deleted
- An upgrade rebuilds the linter by itself: each build lies in `crates/kotlin-lint/target/lint-<digest>`, named after a digest of `Cargo.toml`, `Cargo.lock` and `src`, so a binary of other sources is never used, and an old build is removed after the next one succeeds
- An install from GitHub holds only what the checks use (`.gitattributes` leaves tests, docs, fixtures and CI files out of the archive), and a build leaves the binary alone in `crates/kotlin-lint/target/lint-<digest>`, a few megabytes, not Cargo's intermediate files

### Kotlin rules that are approximate or absent

`kotlin-lint` reads syntax, one file at a time, with no types; [crates/kotlin-lint/APPROX.md](crates/kotlin-lint/APPROX.md) says per rule what is reported and what is missed

- Absent detekt rules (on in the preset or by default): `ForbiddenVoid`, `HasPlatformType`, `SleepInsteadOfDelay`
- `UnsafeCallOnNullableType` reports every `!!` outside tests, which is more than detekt reported without the project's classpath
- Approximate detekt rules, which may miss findings: `ArrayPrimitive`, `AvoidReferentialEquality`, `BooleanPropertyNaming`, `CanBeNonNullable`, `DoubleMutabilityForCollection`, `ForbiddenAnnotation`, `IgnoredReturnValue`, `InjectDispatcher`, `InvalidPackageDeclaration`, `MapGetWithNotNullAssertionOperator`, `MemberNameEqualsClassName`, `NoNameShadowing`, `ObjectLiteralToLambda`, `RedundantHigherOrderMapUsage`, `RedundantSuspendModifier`, `SpreadOperator`, `SuspendFunWithFlowReturnType`, `UnnecessaryAbstractClass`, `UnnecessaryApply`, `UnnecessaryFilter`, `UnnecessaryLet`, `UnnecessaryNotNullOperator`, `UnnecessarySafeCall`, `UndocumentedPublicFunction`, `UnsafeCast`, `UnusedParameter`, `UnusedPrivateClass`, `UnusedPrivateMember`, `UnusedPrivateProperty`, `UnusedUnaryOperator`, `UseAnyOrNoneInsteadOfFind`, `UseCheckNotNull`, `UseIsNullOrEmpty`, `UseOrEmpty`, `UseRequireNotNull`, `UselessCallOnNotNull`, `UselessPostfixExpression`, `VarCouldBeVal`
- Absent ktlint rules: the two `trailing-comma-*` rules (the preset turns them off), `expression-operand-wrapping` (experimental), and `condition-wrapping` and `discouraged-comment-location` (they report nothing)

### Migrating from 0.15.3

- ESLint is gone: Svelte and Vue templates are linted by template-lint, which `avi12-lint` runs on its own
  - delete `eslint.config.js` and uninstall `eslint`, `eslint-plugin-svelte`, `eslint-plugin-vue`, `svelte-eslint-parser`, `vue-eslint-parser` and `typescript-eslint` unless something else of yours uses them
  - a `svelte({ overrides })` or `vue({ overrides })` customization moves to `.templatelintrc.json` (`rules` and `overrides`, as in oxlint); its `ignores` become `ignorePatterns`
  - the `local/*` rule ids are `house/*` now
  - `lint-config/eslint`, `lint-config/eslint/svelte` and `lint-config/eslint/vue` no longer exist
- `--concurrency` and `AVI12_LINT_CONCURRENCY` are gone, and `.verify/eslint-cache/` can be deleted
- Disable comments in a template (`<!-- eslint-disable -->`) are still honoured by `svelte/comment-directive` and `vue/comment-directive`, as ESLint honoured them, and `text-check` still fails them

### Migrating from 0.14.1

- `entrypoints/**` may `export default` in every oxlint preset, like `*.config.ts`; a local override for it can go

- `--staged` checks the staged content in a tree of its own, so another person's unstaged or untracked file in a shared checkout can no longer fail your commit, and `--fix --staged` stages its fixes itself; nothing to change, and nothing to add to `.gitignore`, since the trees live in the system temporary folder

### Migrating from 0.14.0

- `--staged` and `--changed` skip detekt when only Kotlin scripts changed, which crashed it, and give it every Kotlin source once one changed, so a false `RedundantSuspendModifier` on a call into an unchanged file disappears; nothing to change

### Migrating from 0.13.4

- A hook that runs plain `avi12-lint` from lint-staged checks the whole repository, since file arguments are ignored: pass `--staged`
- `--staged` and `--changed` skip tsrs when no source or JSON file changed, and widen a tool to the whole project when its config or a lock file changed

### Migrating from 0.13.3

- The Kotlin `house-abbreviation` rule accepts the name of an `override fun` (such as the IntelliJ platform's `isVcsDir`), since the supertype dictates it; its parameters and locals stay flagged

### Migrating from 0.13.2

- detekt runs once over all Kotlin files, reading its list from `.verify/kotlin-tools/detekt-input.args`, so findings that came from a split run (such as a false `RedundantSuspendModifier`) disappear; nothing to change

### Migrating from 0.13.1

- The Rust `house-no-super-path` rule accepts `use super::*;` in a test module: an inline `#[cfg(test)] mod`, or a file with a top-level `#[test]` function or `#![cfg(test)]`; `use super::item` and `super::super::` paths stay flagged

### Migrating from 0.13.0

- The Rust `house-abbreviation` rule accepts `fn fmt` in an implementation of a formatting trait such as `Display` or `Debug`
- The Rust `house-no-super-path` rule accepts `pub(super)` visibility
- The Rust `house-abbreviation` rule accepts the conversion names of the Rust API Guidelines (C-CONV) that end in `str`, such as `as_str` and `into_boxed_str`

### Migrating from 0.12.0

- `SonarAnalyzer.CSharp` is gone: run `avi12-lint csharp-config`, delete `.avi12-csharp/SonarLint.xml`, and rename every `S107`, `S109`, `S134` and `S1135` entry of `avi12-csharp.local.json` to `house-max-params`, `house-no-magic-number`, `house-max-nesting` and `house-todo-owner` (`"severity": "none"` with a reason, under `diagnostics` or `files`); a numeric threshold for them no longer exists
- `house-no-magic-number` allows only -1, 0 and 1 bare, and `house-max-params` also reads records, primary constructors and indexers
- `house/no-em-dash` and `local/no-em-dash` are gone; the text check owns the rule, and `avi12-lint` now runs it in a TypeScript-only repository too
  - a repository that calls oxlint or ESLint itself must add `avi12-lint text-check` to its lint script, or it no longer checks em dashes
  - remove every `house/no-em-dash` or `local/no-em-dash` entry from the repository's oxlint and ESLint config, and move each exemption to `textCheck.exemptions` in `avi12-lint.config.json`
  - the text check also reads Markdown, CSS and SCSS, and rejects suppress comments (`ast-grep-ignore` included)
- `avi12-lint cpp-config` works in a repository with no root `node_modules`

### Migrating from 0.11.1

The separate packages are now the one package `lint-config`; remove every old
devDependency, add `github:avi12/lint-config#v0.12.0` and the peers the repo
uses (see Install), and rename the paths

| Old                                                                             | New                                                                                                  |
| ------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `oxlint-config-avi12/<name>.json`                                               | `node_modules/lint-config/packages/oxlint-config/<name>.json`                                        |
| `oxlint-plugin-naming/preset.json`                                              | `node_modules/lint-config/packages/oxlint-plugin-naming/preset.json`                                 |
| `oxfmt-config-avi12/oxfmt.json`                                                 | `node_modules/lint-config/packages/oxfmt-config/oxfmt.json`                                          |
| `eslint-config-avi12/svelte, /vue`                                              | `lint-config/eslint/svelte, lint-config/eslint/vue`                                                  |
| `stylelint-config-avi12`                                                        | `lint-config/stylelint`                                                                              |
| `fallow-config-avi12/fallow.json`                                               | `node_modules/lint-config/packages/fallow-config/fallow.json`                                        |
| `biome-config-avi12`                                                            | `lint-config/biome`                                                                                  |
| `avi12-lint/<name>`                                                             | `lint-config/avi12-lint/<name>`, the `avi12-lint` and `avi12-svelte-check` commands keep their names |
| `house-rules-avi12/<name>`                                                      | `lint-config/house-rules/<name>`                                                                     |
| `ast-grep-rules-avi12`                                                          | `node_modules/lint-config/packages/ast-grep-rules`                                                   |
| `rust-config-avi12, cpp-config-avi12, csharp-config-avi12, kotlin-config-avi12` | `node_modules/lint-config/packages/<language>-config`                                                |

- An `ignoreDependencies` entry for an old name can go; keep `.fallowrc.json` fresh with `avi12-lint fallow-config`
- The language presets and ast-grep packs now always come installed, so a repo with Rust, C++, C# or Kotlin is checked against them: run `avi12-lint rust-config`, `cpp-config` or `csharp-config` and commit the result, even if the repo never added that preset
- Generated language configs name the new package in their headers, so run the generator again
- `avi12-lint` no longer calls `pnpm exec`; it puts every `node_modules/.bin` on the PATH, so it runs under Bun or pnpm
- The Migrating notes below name the packages as they were then

### Migrating from 0.10.0

- `avi12-lint` ships a second command, `avi12-svelte-check`, for a repo with `svelte-check` and `tsrs` installed
  - it runs the repo's own svelte-check with `--tsgo`, its TypeScript 7 mode, and hands that mode to tsrs: svelte-check finds its compiler by the names `@typescript/native` and `@typescript/native-preview`, and the command makes it find `tsrs` first
  - the rewrite happens in memory when the command runs, so there is no pnpm patch to keep: a repo that patched svelte-check for this drops the patch and sets the script to `avi12-svelte-check --tsconfig ./tsconfig.json`
  - TypeScript 6 stays installed, svelte-check still uses it to turn Svelte into TypeScript; only the type check of those files runs on tsrs
  - svelte-check releases that move the code it rewrites make the command stop with a message instead of running half-patched; `avi12-lint/svelte-check` exports the pure `patchSvelteCheck`

### Migrating from 0.9.0

- A repository with C# (a `*.csproj`) now also runs `dotnet format` and `dotnet build` with the analyzers as errors
  - add `csharp-config-avi12` as a devDependency (`github:avi12/lint-config#v0.10.0&path:/packages/csharp-config`), keep the repo's own exemptions in `avi12-csharp.local.json` at the repo root and run `avi12-lint csharp-config`; commit what it writes (`.editorconfig`, `Directory.Build.props`, `.avi12-csharp/`) and run it again after bumping the tag; the runner fails when a generated file is stale; add `.verify/` to `.gitignore`
  - the generated `.editorconfig` replaces the repo's own: layout is the Google one (2-space indents, K&R braces), constants are CONSTANT_CASE, fields and locals are camelCase with no underscore, and every rule that is off says why; a repo with its own `Directory.Build.props` imports `.avi12-csharp/analyzers.props` from it
  - `dotnet format` runs with the fixers that delete a member or change a type visibility excluded, because the workspace it loads has no XAML-generated code: do not run `dotnet format` by hand without `--exclude-diagnostics IDE0051 IDE0052 IDE0060 RCS1213 RCS1163 CA1515` in a WinUI or WPF app
  - the .NET SDK 8 or newer is found on the PATH (a missing one is a one-line notice and the steps are skipped; `AVI12_LINT_REQUIRE_CSHARP=1` turns a notice into a failure); the build goes into `.verify/csharp-artifacts` and never touches bin or obj; `AVI12_LINT_CSHARP_MEMORY_MB` (6144) and `AVI12_LINT_CSHARP_TIME_LIMIT_MS` (1200000) set the guard
  - `avi12-csharp.local.json` keys: `diagnostics`, `files` and `directories` (a rule id to a severity and a reason), `options`, `properties` and `thresholds` (a value and a reason), `banned` and `unbanned`, `generatedPaths` (a glob to a reason), `sections` (extra `.editorconfig` sections, such as `end_of_line = crlf`) and `targets`
  - `--only=csharp` runs these steps and the ast-grep C# pack; `--changed` formats the changed files and builds the target that owns them
- The `plan` export gained a `csharp` argument and a `family` on every ast-grep step, so `--only=rust`, `--only=cpp`, `--only=csharp` and `--only=kotlin` now include that language's ast-grep step; the `avi12-lint` exports `csharp` and `csharp-config` are new
- `house-rules`: the C# cells for `no-unchecked-cast` (IDE0020 instead of IDE0038) and `narrowest-visibility` (CA1515 added) changed

### Migrating from 0.8.0

- A repository with C++ (a `CMakeLists.txt`, a `*.vcxproj`, a `.clang-format` or a `.clang-tidy`) now also runs `clang-format` and `clang-tidy`
  - add `cpp-config-avi12` as a devDependency (`github:avi12/lint-config#v0.9.0&path:/packages/cpp-config`), keep the repo's own exemptions in `avi12-cpp.local.json` at the repo root and run `avi12-lint cpp-config`; commit what it writes (`.clang-format`, `.clang-tidy`, and a `.clang-tidy` in each folder named under `tidy.directories`) and run it again after bumping the tag; the runner fails when a generated file is stale
  - LLVM is found on the PATH, in Visual Studio's `VC/Tools/Llvm` folder or in `C:/Program Files/LLVM/bin` (`AVI12_LINT_LLVM_BIN` names another); a missing tool is a one-line notice and the step is skipped (`AVI12_LINT_REQUIRE_CPP=1` turns a notice into a failure); on Windows the Visual Studio x64 environment is read once from `vcvars64.bat` so clang finds the MSVC and SDK headers
  - `avi12-cpp.local.json` keys: `sources` (`include` and `exclude` regexes over repo-relative paths; vendored, build and output folders are always out), `database` (where the compile flags come from, below), `format` (a clang-format key to set, or `null` to drop), and `tidy`: `enable` (extra checks), `disable` (a check name to its reason), `options` with `optionReasons` (every option needs a reason), `headerFilterRegex`, `directories` (a folder to `disable`, `options` and `optionReasons`, written as a `.clang-tidy` that inherits the root one), and `ignoredPaths` (a regex to its reason: findings in generated code, such as a C++/WinRT projection, do not fail a unit)
  - the compile database is written to `.verify/clang-tidy` from one of three sources: `{ "path": "build/native-Release/compile_commands.json", "externalIncludes": "regex" }` for a CMake database (precompiled header flags are dropped, an include folder matching the regex becomes external), `{ "buildscript": { "file", "project", "includeRoot", "flags" } }` for a sighmake buildscript (the standard, the solution and project defines and the include folders are read from it, so there is no second copy), or `{ "flat": { "standard", "defines", "includes", "flags" } }`
  - `clang-format --dry-run --Werror` runs once over every covered file, batched by the argument budget, never one process per file (`--fix` runs it with `-i`)
  - `clang-tidy` runs one process per translation unit through a pool bounded by the CPU count, by free memory over a unit's measured cost and by `AVI12_LINT_CPP_MEMORY_MB` (8192), `AVI12_LINT_TIDY_JOBS` sets the size; a unit that passed is not run again until the tool, the `.clang-tidy`, its compile arguments, the unit or a project header it includes changes (`.verify/clang-tidy-cache`; add `.verify/` to `.gitignore`); `--changed` and `--staged` run the changed units and the units that include a changed header
  - `clang-tidy` fixes are opt in: `AVI12_LINT_TIDY_FIX=1 avi12-lint --fix` exports each unit's fixes, merges them as `clang-apply-replacements` does, applies them once and then formats; run it until it reports 0 files; a fixer can still write wrong code, so build and test afterwards (the fixer made `DllMain` and `wmain` static before `misc-use-internal-linkage` was switched off, and rewrote `modernize-use-ranges` calls into code that does not compile, which is off too)
  - `--only=cpp` runs these steps alone
- The `plan` export gained a `cpp` argument, and the `avi12-lint` exports `cpp`, `cpp-config`, `cpp-fixes`, `cpp-tidy` and `cpp-tools` are new

### Migrating from 0.7.0

- A repository with a `Cargo.toml` now also runs `cargo fmt --check`, `cargo clippy --all-targets --all-features --keep-going -- -D warnings`, `cargo machete` and `cargo deny check` per Cargo root (a `[workspace]` manifest, or a package that lies in none), one after another under a guard of their own (`AVI12_LINT_RUST_MEMORY_MB` 8192, `AVI12_LINT_RUST_TIME_LIMIT_MS` 30 minutes)
  - add `rust-config-avi12` as a devDependency (`github:avi12/lint-config#v0.8.0&path:/packages/rust-config`) and run `avi12-lint rust-config` once; commit what it writes, and run it again after bumping the tag (the runner fails when the generated files are stale)
  - clippy has no `extends`, so the generator writes `clippy.toml`, `rustfmt.toml` and `deny.toml` next to each root's manifest, and a block between `# avi12-lint:begin` and `# avi12-lint:end` at the end of every manifest: `[workspace.lints.*]` in the workspace root, `[lints] workspace = true` in each member, `[lints.*]` in a package outside a workspace
  - a manifest that already has `[lints]` tables is reported, not overwritten: move them into `avi12-rust.local.toml` (next to the root manifest) and delete them
  - an exemption is a key in `avi12-rust.local.toml` with a comment saying why, never an `#[allow]` (`clippy::allow_attributes` is denied): `[rust]` and `[clippy]` change a lint level for the workspace, `[member.<crate>.rust]` and `[member.<crate>.clippy]` for one crate (a crate that calls Win32 sets `unsafe_code = "allow"`), `[clippy-config]` and `[rustfmt]` change a `clippy.toml` or `rustfmt.toml` key, `[deny.<table>]` a `deny.toml` table (a key replaces the preset's, arrays included)
  - the lints that bite an application crate hardest are `missing_docs`, `unreachable_pub`, `as_conversions`, `expect_used`, `indexing_slicing` and `min_ident_chars`; a Tauri app lists `missing_docs = "allow"` for its own package, since nothing in it is a public API
  - clippy builds into `.verify/rust-target` (so it never waits for the lock of a dev build; add `.verify/` to `.gitignore`); `AVI12_LINT_RUST_TARGET=shared` uses Cargo's own target directory, and a `CARGO_TARGET_DIR` in the environment is respected; `CARGO_BUILD_JOBS` is 4
  - `--fix` runs `cargo fmt` and `cargo clippy --fix --allow-dirty --allow-staged`; machete and deny never fix; `--changed` and `--staged` keep only the crates that own a changed `.rs` file (a changed manifest, lock file or lint config means the whole root, and `cargo deny` runs only then); `--only=rust` runs these steps alone
  - a missing `cargo`, clippy, rustfmt, machete or deny is a one-line notice with the install command and the step is skipped (`AVI12_LINT_REQUIRE_RUST=1` turns a notice into a failure); `AVI12_LINT_RUST_DENY_FETCH=0` runs `cargo deny` offline
  - `AVI12_LINT_RUST_PRESET` points the generator at a preset folder other than the installed one
- `--only=kotlin` now works through a `family` on each step, so `--only=rust` and `--only=kotlin` share one filter
- The matrix text for the Rust rows says what the config does (thresholds, the short names that pass)

### Migrating from 0.6.0

- A repository with Kotlin now also runs `ktlint` and `detekt` (serial, one JVM at a time, `-Xmx768m`), without Gradle
  - add `kotlin-config-avi12` as a devDependency (`github:avi12/lint-config#v0.7.0&path:/packages/kotlin-config`) and a Java 17 or newer runtime; the runner says so when either is missing and skips both tools (`AVI12_LINT_REQUIRE_KOTLIN=1` turns the skip into a failure)
  - the two CLI jars are downloaded once into `.verify/kotlin-tools` and checked against the SHA-256 pinned in `tools.json`; `.verify/` belongs in `.gitignore`
  - ktlint reads the preset `.editorconfig` as its default, so the repo's own `.editorconfig` wins on any property it sets; detekt reads the preset `detekt.yml` and then the repo's own `detekt.yml` (the shallowest one), whose keys win, so an exemption is a key in that file with a comment saying why
  - `--fix` runs `ktlint --format`; detekt never autocorrects; `--changed` and `--staged` pass ktlint only the Kotlin files that changed; `--only=kotlin` runs these two steps alone
  - detekt gets its own jar as the classpath, so the rules that need type resolution (`BooleanPropertyNaming`, `VarCouldBeVal`, `UnsafeCast`, `UnnecessaryLet`, `ForbiddenAnnotation`) run against the Kotlin standard library; `AVI12_LINT_KOTLIN_TYPES=0` drops the classpath, which is three times faster and runs those rules not at all
  - `UnusedImports` and `UnnecessaryParentheses` are off (ktlint owns imports and its mixed-condition-operators needs the parentheses); `UnreachableCode` and `UnreachableCatchBlock` are off in the preset: with a partial classpath they flag every call into an unresolved library, and the Kotlin compiler reports them exactly
- The matrix text for `max-nesting`, `identifier-length` and `no-unchecked-cast` now says what the Kotlin config does

### Migrating from 0.5.1

- Nothing changes for a TypeScript-only repository: no language step is planned without a marker file
- A repository with Rust, C++, C# or Kotlin (`Cargo.toml`, `CMakeLists.txt`, `.clang-tidy`, `.clang-format`, a `*.csproj`, `build.gradle.kts` or `detekt.yml` at any depth) now also runs, under the memory and time guard
  - one `ast-grep <language>` step per language, with the rule pack `ast-grep-rules-avi12` (add both `@ast-grep/cli` and the pack as devDependencies; the runner says so when either is missing and skips that language)
  - one `text-check` step: a suppress comment (`#[allow(`, `NOLINT`, `#pragma warning disable`, `@Suppress`, `SuppressMessage`, `#pragma clang diagnostic ignored`, `eslint-disable`) or an em dash is an error
- An exemption of the text check lives in `avi12-lint.config.json` as `textCheck.exemptions` (`files` globs, `rules` of `no-suppress-comment` or `no-em-dash`, and a `reason` that is required); an ast-grep rule exempts files with `ignores` and a `note`
- `avi12-lint text-check [files]` runs the text check alone
- `house-rules-avi12` ships `tool-ids/*.txt` (every rule id of clippy, rustc, clang-tidy, the Roslyn analyzers, detekt and ktlint); `pnpm ids:refresh` regenerates them

### Migrating from 0.5.0

- `vue()` turns off every layout rule of `eslint-plugin-vue` that oxfmt owns (it formats `.vue` templates), and makes the plugin's warnings errors

### Migrating from 0.4.15

- New, optional: `eslint-config-avi12/vue` for Vue repos; install `eslint`, `eslint-plugin-vue`, `vue-eslint-parser` and `typescript`, write `export default vue();`
- `eslint-config-avi12` declares its Svelte and Vue plugins as optional peers; a Svelte repo changes nothing
- `avi12-lint` plans ESLint when the repo holds `.svelte` or `.vue` files, and passes stylelint, oxlint and oxfmt the `.vue` files too
- oxlint's `.svelte` override (no unused-import or unused-variable judgement) now covers `.vue`

### Migrating from 0.4.14

- The stylelint preset now allows the font-relative units `ch`, `lh`, `rlh`, `ex`, `cap` and `ic` (they were banned through `stylelint-config-ccb`); a consumer that rewrote them to `em` can restore the originals
- Still banned, as print or non-layout units: `cm`, `mm`, `Q`, `in`, `pc`, `pt`, `s` (use `ms`), `grad`, `rad`, `turn`, `dpcm`

### Migrating from 0.4.13

- `typescript/consistent-type-assertions` (`assertionStyle: never`) is now in the base oxlint preset, so a consumer that never had its own copy starts seeing errors on every `as Type`, `<Type>x` and `{} as T`; `as const` and `satisfies` are fine
- Fix by narrowing: a type guard, a `zod` parse for loose data, `satisfies`, a typed annotation or a narrowing helper
- For the few genuine cases add an oxlint `overrides` entry with `files` listing the file and `"typescript/consistent-type-assertions": "off"`, and write the reason in the repository's CLAUDE.md; tests are not exempt unless listed

### Migrating from 0.4.12

- `avi12-lint` runs oxlint with `--disable-nested-config`, so a git submodule or a nested folder with its own `.oxlintrc.json` no longer fails with "Plugin name 'naming' is already registered"; `ignorePatterns` never stopped that discovery; set `AVI12_LINT_NESTED_CONFIG=1` or pass `--nested-config` for a repo that relies on nested configs; a native `oxlint` run (outside `avi12-lint`) needs `oxlint --disable-nested-config` itself
- `oxfmt-config-avi12` sets `endOfLine` to `lf`; on Windows add `* text=auto eol=lf` to `.gitattributes` (or set `core.autocrlf` to `false`) so a CRLF checkout does not list files as modified after `--fix`; one `--fix` run turns CRLF into LF and a second changes nothing
- fallow `extends` replaces arrays instead of merging them, so one local `ignoreDependencies` entry dropped the preset list; keep local additions in `fallow.local.json` and run `avi12-lint fallow-config` to write `.fallowrc.json` with the preset and your entries united (arrays united, objects merged, scalars from the local file); `fallow-config-avi12` now exports `./fallow.json`
- `avi12-lint --full` (or `AVI12_LINT_FALLOW_FULL=1`) runs `fallow` over the whole tree under the same memory and time guard; without it fallow still runs only with `--changed`, since a full audit is the costly one

### Migrating from 0.4.11

- `naming/convention` applies `allowedNames` and `allowedPatterns` to every selector it checks (functions, variables, parameters, members, enum members, classes, type names and type parameters), so a `fileOverrides` entry kept only for a framework-mandated function or component name can go
- `stylelint-config-avi12` is now a JS preset (`stylelint.mjs`) that drops any rule the installed stylelint does not know, and supports stylelint 17 and 18; the peer range is `^17.0.0 || ^18.0.0`, so a `^17` pin kept as a workaround can be lifted; keep `extends: ["stylelint-config-avi12"]`
- A single `avi12-lint --fix` run settles one-line object arguments; a test now asserts a second run changes nothing

### Migrating from 0.4.10

- The `../` import ban is now `house/no-parent-imports`, a rule of its own: a `no-restricted-imports` block in your config no longer replaces it, so imports that slipped through before are errors now; replace them with `@/path`
- Enum-like objects need string-literal values (or exported numbers with a matching `typeof X[keyof typeof X]` alias): a numeric config object such as `{ min: 0, max: 10 } as const` may use camelCase members again
- `fallow-config-avi12` ignores the lint packages as unused dependencies, so drop any `ignoreDependencies` entries you added for them
- `house/google-syntax` no longer flags a condition whose later operand uses the narrowing of an earlier one (`typeof x === "string" && x.length > 0`, `isFoo(x) && x.bar`); independent compounds are still flagged

### Migrating from 0.4.9

- The `../` import ban now matches every depth: `../a/b.ts`, `../../x`, a bare `..` and dynamic `import("../x")` are errors, where only `../x` was before; replace them with `@/path` imports
- The stylelint preset keeps the value of a `-winui-*` property as written (`-winui-based-on: CaptionTextBlockStyle`); `value-keyword-case` still applies to every other property

### Migrating from 0.4.8

- Run `avi12-lint --fix` once: `object-shorthand` (oxlint, native, with `avoidExplicitReturnArrows`) turns a property whose value is a block-bodied arrow into a method, including quoted and computed keys, `async` and typed parameters; an arrow that uses `this` and an expression-bodied arrow stay as they are
- `reportUnusedDisableDirectives` is `off`: disable comments are banned by `no-warning-comments`, and oxlint reported "unused directive" inside ignored folders that carry their own `.oxlintrc.json` (a git submodule such as `companion/winui`); `ignorePatterns` of the root config does not reach a nested config, so for a submodule with its own config run `oxlint --disable-nested-config` or delete the nested config
- A unicode escape of the em dash survives every fixer (a test covers oxlint, oxfmt and ESLint); a literal em dash in the file you wrote came from the editor, not from a fixer

### Migrating from 0.4.7

- `avi12-lint --staged` and `--changed` split the file arguments of oxlint, ESLint, stylelint and oxfmt into batches under a character budget (6000 on Windows, whose command line stops at 8191 characters, 100000 elsewhere), so about 150 or more files no longer fail with "The command line is too long"; set `AVI12_LINT_ARG_BUDGET` to change it
- Batches of one step run one after another, and a step fails if any batch failed; `avi12-lint` exits 0 when every step passed and 1 when any step failed

### Migrating from 0.4.6

- `@stylistic/function-paren-newline` is dropped from the oxlint preset: oxfmt owns the parentheses of multi-line calls and arrows, and the two rules looped; delete any override that restates it
- `house/expand-nested-type-literal` leaves the type literal of a parameter to oxfmt in method signatures, function and constructor types, call and construct signatures and arrow parameters, as it already did for functions
- `house/google-syntax` allows a written return type of `never` and an assertion signature (`asserts value is string`), beside type predicates
- `avi12-lint --staged` and `--changed` pass only the selected files to oxlint, ESLint, stylelint and oxfmt (check mode); oxfmt formats only the extensions it supports and is skipped when none changed
- `fallow audit` runs only with `--changed`, as `fallow audit --base <merge base with main>`; `--staged` skips it and prints a message, since the index has no base
- `avi12-lint` never installs or rewrites a Git hook, and declares no install scripts; a `.git/hooks/pre-commit` that changes on `pnpm install` comes from the consumer's own `prepare` script (`simple-git-hooks` or `husky`), so remove that script or its config to stop it

### Migrating from 0.4.5

- `house/google-syntax` leaves a lone comparison inline (`status === PlayerStatus.PLAYING`, `value instanceof Date`, `left === right`), like a lone `x === null`
- `house/google-syntax` no longer reports a compound whose operands are only truthiness tests of identifiers or member chains (`!a || !b`, `a && b.c`) or narrowing checks; a call, or several comparisons that do not narrow, is still reported
- `id-length` already allows `_`, `i`, `j`, `x`, `y`, `id`, `to`, `on`, `ok` and `T` in the preset; to allow one more name, such as an interface `FS` merged with a third-party type, restate the rule in an oxlint override with the full list, because options replace and do not merge: `"id-length": ["error", { "min": 3, "exceptions": ["_", "i", "j", "x", "y", "id", "to", "on", "ok", "T", "FS"], "properties": "never" }]`; keep the reason in the override's neighbouring config notes, not in a comment

### Migrating from 0.4.4

- The Node heap cap does not reach the native `fallow` binary, which ran to 38 GB in a repo that ships js-dos files; `avi12-lint` now watches the spawned fallow process tree every second and terminates exactly that tree (`taskkill /T /F /PID` on Windows, `kill -9` of the tree elsewhere, never by name) past 4096 MB or 300 s, and fails the step with a message
- `AVI12_LINT_FALLOW_MEMORY_MB` and `AVI12_LINT_FALLOW_TIME_LIMIT_MS` change the limits
- `fallow-config-avi12` ignores `**/*.wasm`, `**/*.jsdos`, `**/*.min.js`, `**/vendor/**`, `**/.output/**`, `**/.wxt/**`; a repo that analyses vendored code on purpose overrides `ignorePatterns`

### Migrating from 0.4.3

- `avi12-lint` no longer declares `eslint-config-avi12` as a peer, which does not exist on npm and failed to install in repos without Svelte files; the concurrency and cache flags now live in `avi12-lint/eslint-flags`, and `eslint-config-avi12/defaults` and its re-exports (`clampConcurrency`, `eslintFlags` and the constants) are gone; only `IGNORES` stays
- `avi12-lint --fix` ends with oxfmt, after the last oxlint pass, and plans oxfmt when only its binary is installed, so no odd indentation or trailing space is left
- oxfmt hugs a function parameter's type literal onto the parameter line, which `house/expand-nested-type-literal` expanded again forever; the rule now leaves parameter types to oxfmt, and `@stylistic/object-property-newline` is dropped, since the house rules already own property layout and its fix split members mid-line; the fixture of `test/clash.test.js` holds a type literal, a nested object and a parameter type, so oxfmt and oxlint settle in either order
- `fallow audit` in `--changed` and `--staged` runs with `NODE_OPTIONS=--max-old-space-size=4096` (added to any `NODE_OPTIONS` you set), because it once grew to 38 GB on a dirty tree

### Migrating from 0.4.1

- `house/expand-nested-object-expression` now replaces the gap between tokens, so its fixes leave no odd indent or trailing space
- `house/google-syntax` no longer reports a compound condition whose operands are all narrowing checks (`===` or `!==` against a literal, `typeof`, `in`, `instanceof`), up to four levels of `&&` and `||`, because extracting it into a named boolean breaks TypeScript narrowing of a union; a compound condition with any other operand is still reported

### Migrating from 0.4.0

- `no-magic-numbers` is now `house/no-magic-numbers`: a numeric literal type is exempt anywhere (`Exclude<T, 720 | 480>`), a literal inside a `const` initializer, an enum member, a class property or a `parseInt` radix is named already, and `0`, `1`, `-1` and `2` are allowed
  Turn it off for files with an oxlint override of `house/no-magic-numbers`
- oxlint no longer judges unused imports or variables in `.svelte` files, since it sees the script block and not the markup
  The Svelte ESLint layer owns them: `unused-imports/no-unused-imports` runs there with the template in view, and `eslint-config-avi12` now depends on `eslint-plugin-unused-imports`
- `avi12-lint` passes oxfmt your `.gitignore` and `.prettierignore` and the preset's default ignore set: `.claude`, `_locales`, `locales`, lock files, `.wxt`, `.output`, `.svelte-kit`, `dist`, `build` and `coverage`
  oxfmt has no `extends`, so a copied `.oxfmtrc.json` cannot inherit them; the runner reads `ignorePatterns` from `oxfmt-config-avi12/oxfmt.json`
  Add more with `ignorePatterns` in your `.oxfmtrc.json`, or a line in `.gitignore` or `.prettierignore`

### Migrating from 0.3.0

- Drop from `devDependencies` when the repo has no `.svelte` files: `eslint`, `eslint-config-avi12`, `eslint-plugin-svelte`, `svelte-eslint-parser`, and delete `eslint.config.js`
- With `.svelte` files keep `eslint`, `eslint-config-avi12`, `eslint-plugin-svelte`, `svelte-eslint-parser` and `typescript`, and write `export default svelte();`; `base()` and the `formatter` option are gone
- `eslint-plugin-unused-imports`, `eslint-plugin-perfectionist`, `@stylistic/eslint-plugin`, `eslint-plugin-jsdoc`, `eslint-plugin-import-newlines` and `typescript-eslint` are never yours to install: `oxlint-config-avi12` carries the ones it needs
- Keep `oxlint` at 1.90 or later; the plugins load from the files in `oxlint-config-avi12/plugins`
- `allowPositionalParameters` becomes an oxlint override of `house/positional-parameters`; `sourceFiles: []` becomes extending `oxlint.json` instead of `library.json`
- Run `avi12-lint --fix` once; it runs oxlint, oxfmt and oxlint again, since one oxlint pass leaves fixes that overlap

## Runner

`avi12-lint` plans a tool only when its config file or binary exists
Default run: oxlint (type-aware through `tsrs-lint` when installed), `tsrs --noEmit` when installed,
stylelint, oxfmt and template-lint
template-lint is planned only when the repo holds a `.svelte` or `.vue` file, and it gets those files alone
Output is printed per tool when it finishes, so lines never interleave

| Flag              | Effect                                                                                                           |
| ----------------- | ---------------------------------------------------------------------------------------------------------------- |
| `--fix`           | fixes instead of checking; tools then run one after another, so fixers never race                                |
| `--changed`       | only the files that differ from the merge base with `main`, plus untracked ones; fallow audits against that base |
| `--staged`        | only the staged files, as they are in the index, for lint-staged; fallow is skipped                              |
| `--full`          | also runs fallow over the whole tree, under the memory guard                                                     |
| `--nested-config` | lets oxlint load nested `.oxlintrc.json` files                                                                   |

- With `--changed` or `--staged`, oxlint, template-lint, stylelint and oxfmt get the file list, and `fallow audit --base` gets the merge base (`--changed` only);
  tsrs checks the whole project, as a type error can sit in an untouched file
- A tool with no matching changed file is skipped, tsrs among them, and a language's tools are neither probed nor downloaded
- A changed lock file, or a tool's own config (`.oxlintrc.json`, `tsconfig*.json`, `detekt.yml`, `.editorconfig`, ...), makes that tool check the whole project
- With `--staged`, type-aware oxlint also checks the whole project without fixing, removed files count, and `cargo clippy` includes the crates that depend on a changed one
- In lint-staged use a function, which gets no file list: `export default { "*": () => "avi12-lint --fix --staged" };`
- `--staged` checks the index, not the working tree, so in a checkout several people or agents share, one person's half-written file never fails another person's commit:
  - the index is materialized into a tree outside the repository (`git read-tree --reset -u` of `git write-tree` with a private index, so the repository's own index is never written), every step runs there, and the output names the real files
  - unstaged edits and untracked files are invisible to every tool, the type check and type-aware oxlint included; ignored paths (`node_modules`, `dist`, `target`, generated files) are linked in, folders as junctions or symlinks, files up to 8 MB copied
  - per-file tools still get only the staged files; whole-project checks (tsrs, type-aware oxlint, detekt, clippy) see the staged state of every file, so they report what the staged change breaks anywhere and nothing that another person's unstaged work breaks
  - with `--fix`, the fixers run in that tree; a staged file a fixer changed gets the fixed blob in the index and the same change in the working tree (merged into unstaged edits with `git merge-file`); a fix that overlaps unstaged edits is not applied and fails the run, naming the file
  - the trees live in `<temp>/avi12-lint-staged/<repo>/slot-N` (`AVI12_LINT_STAGED_DIR` moves them), up to 4 per repository, each locked by one run, and are synced incrementally: the first run writes every file, a later one only what changed, which costs about 0.5 to 1 s on a 3800-file repository
  - when the tree cannot be built (an index with conflicts, every slot busy, a run from a subfolder), the run says why and checks the working tree as before; `AVI12_LINT_STAGED_TREE=0` turns the tree off
- Rust, C++, C# and Kotlin: a language is detected by its marker file; each gets its own `ast-grep` step over its changed files outside `target`, `build`, `bin`, `obj`, `vendor` and other build or dependency folders (the whole project with those folders excluded otherwise), plus one `text-check` step; both are guarded like fallow (`AVI12_LINT_FALLOW_MEMORY_MB`, `AVI12_LINT_FALLOW_TIME_LIMIT_MS`)
- Kotlin: `ktlint` and `detekt` run from cached CLI jars over the repo's Kotlin files (changed ones with `--changed`), in the same watchdog; ktlint is batched to fit a Windows command line and detekt runs once with its list in an argument file; the report is one line per finding, `file:line:column  tool/rule  message`, then a count; Java 17 or newer is required
- Rust: per Cargo root, `cargo fmt --check`, `cargo clippy`, `cargo machete` and `cargo deny check` as serial guarded steps, with the report as the tool prints it; a stale generated config or a manifest with its own `[lints]` fails the run
- `fallow audit` runs with its Node heap capped at 4 GB (`--max-old-space-size=4096`), a guard against a runaway audit on a dirty tree

### Measured on a 2263-file TypeScript and Svelte codebase

| Run                | Time      | Peak memory |
| ------------------ | --------- | ----------- |
| oxlint type-aware  | 2 s       | n/a         |
| `tsrs --noEmit`    | 0.8 s     | n/a         |
| changed files only | about 3 s | under 1 GB  |

Concurrency 2 is the sweet spot: `auto` costs three times the memory for little gain

### Measured on a small fixture

150 TypeScript files and 10 Svelte files, run one after another, no cache

| Setup                        | ESLint      | oxlint    | oxfmt  | Peak memory |
| ---------------------------- | ----------- | --------- | ------ | ----------- |
| 0.3.0: ESLint on everything  | 3.5-4.9 s   | 0.35 s    | 0.25 s | 250-270 MB  |
| 0.4.0: ESLint on Svelte only | 2.0-2.2 s   | 2.0-2.1 s | 0.25 s | 205-215 MB  |
| 0.4.0, no Svelte files       | not started | 2.0-2.1 s | 0.25 s | 205-215 MB  |

The work moved into oxlint, which pays about 0.3-0.7 s to load each JS plugin; the sequential total is about the same, the peak is lower, and a TypeScript-only repo loses the ESLint run altogether

### Why not the GPU

It was tested and rejected

- No GPU linters exist; parsing and rule logic are branchy, serial work
- The one step a GPU could take is hashing for the cache, and hashing is 30 times cheaper than reading the files
- The machine plays VRAM-heavy games, and lint must never compete with them

## Tests

`bun run test` lints small fixtures at concurrency 1; the runner tests only build plans and run nothing

- parity: ESLint reports nothing on a `.ts` file, oxlint reports the same with and without Svelte files, and oxlint bans `any` in the script of a `.svelte` file
- clash: no rule is enforced by both ESLint and oxlint, no opposing pair is on,
  one layout rule owns each aspect of a Svelte file, and oxlint, oxfmt and ESLint fixing settles
  to one result in both fixer orders
- naming: `allowedNames`, `allowedPatterns`, `presets` and `fileOverrides` work and demand a reason
- presets: the browser and webextension globals, the library preset and the positional-parameters override, the former ESLint rules running in oxlint
- runner: the plan (default, fix, changed, staged, type-aware, overrides), and the concurrency clamp
- rust: the generator (preset merged with the local file, idempotent, CRLF-safe), the plan with a fake tool probe, and fixture crates run through the real tools: every configured lint flags exactly the marked lines, a clean crate flags nothing, `cargo fmt` and `clippy --fix` settle in one pass, deny and machete accept a clean crate; each skips with a message when the tool is not installed

CI runs the same on every push (`.github/workflows/ci.yml`)
