# Type-bound detekt rules

Ground truth is the detekt 1.23.8 jar run the way the preset runs it: no `--classpath`, so no
binding context. detekt skips every rule marked as needing type resolution in that case.
Probed on the preset fixtures (`UnsafeCast.kt`, `UnnecessaryLet.kt`, `UnsafeCallOnNullableType.kt`)
and on scratch samples: the jar reports none of the rules in the first table.

## Not built: the real tool is silent

| Rule | Decision | Reason |
|------|----------|--------|
| CanBeNonNullable | (c) drop | Needs types; the jar reports nothing without a classpath. |
| RedundantSuspendModifier | (c) drop | Needs call resolution (which callee suspends); silent in the jar. |
| SuspendFunWithFlowReturnType | (c) drop | Needs the return type's resolved name; silent in the jar. |
| UnnecessaryLet | (c) drop | Needs nullability of the receiver; silent (fixture `value.let { it.length }` gives nothing). |
| UnsafeCallOnNullableType | (c) drop | `!!` on a non-null type is only wrong with types; silent in the jar (fixture gives nothing). |
| UnsafeCast | (c) drop | Needs the static type; silent in the jar (fixture `1 as String` gives nothing). |

Reporting any of them from syntax alone would be a false positive against the real tool, so the
honest decision is to match it and report nothing. If the gate ever runs detekt with a
classpath, these come back as (b) candidates at the earliest.

## Built from one file's syntax: (a) with misses, never extra

Facts are same-file: a private member, a parameter and a local cannot be seen by another file.
Method: find the declaration with tree-sitter, count whole-word occurrences of its name in its
scope (comments left out, strings and templates counted); one occurrence, the declaration, means
unused. Any other mention keeps it, so a shadowed name or a named argument of the same name
hides a real finding (a miss) but never makes a false one.

| Rule | Decision | Scope and exemptions (probed against the jar) |
|------|----------|-----------------------------------------------|
| UnusedPrivateMember | (a) | `private fun`, whole file; `operator` exempt; annotations do not exempt; KDoc mentions do not count. Message `Private function \`x\` is unused.` at the name. |
| UnusedPrivateProperty | (a) | `private val/var` (top level and member, whole file), primary constructor parameters that are not a property or are `private val/var` (class text), secondary constructor parameters (constructor text), local `val/var` (enclosing function, lambda, accessor or initializer). Skipped: destructuring, `by` delegates for locals, classes that are data, annotation, enum, interface, value, inline, expect or actual. `allowedNames` default `_|ignored|expected|serialVersionUID`. |
| UnusedParameter | (a) | Parameters of `fun` declarations (local ones too), counted in the function text including defaults. Exempt as the jar does: `override`, `open`, `abstract`, `operator`, `external`, `protected`, expect/actual, no body, any member of an interface, top-level `main`, `@Suppress("UnusedParameter")`. `allowedNames` default `ignored|expected`. |

`allowedNames` is read from the detekt config as an alternation of plain names; other regular
expression syntax is not understood.

## Known misses (accepted)

- A name that shadows another in the same function (`fun f(a: Int) { { a: Int -> 1 } }`).
- A name used only as a named-argument label or a member of another object.
- Private functions used only by themselves are not reported (the jar agrees).

## Parse errors

A file with a tree-sitter `ERROR` node is skipped by these three rules, because a misparsed
declaration could name something that is not there. 23 of the 1519 files of the intellij-svelte
host do that today (single-line class bodies with `;`, `object O : I {`, and similar). A
`MISSING` node (an inserted separator) is harmless and does not skip the file.

## Evidence

- Over the 1519 host files: jar 0, ours 0, `node scripts/compare.mjs --tool detekt --rule R`
  prints SAME for each of the three rules.
- Fixtures `UnusedParameter.kt` and `UnusedPrivateMember.kt` match the jar (line, column, rule).
- A 60-line probe of exemptions: 25 of 26 jar findings reproduced, 0 extra (the one miss is
  the shadowing case above).
