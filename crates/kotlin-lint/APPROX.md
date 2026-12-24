# Detekt rules that need types

The lint gate always ran detekt 1.23.8 with its own jar as the classpath, so its type-bound rules did
fire. This linter has no types. Each rule below is decided from one file's syntax and stays quiet when
that is not enough: a miss is possible, a finding detekt would not make is a bug.

`scripts/compare.mjs` runs detekt the same way (one run, `--classpath`, `--build-upon-default-config`).
Without the classpath these rules are silent, which once made them look unnecessary.

| Rule | What is reported | What is missed |
|------|------------------|----------------|
| `UnsafeCallOnNullableType` | Every `!!` outside tests | Nothing; on a type that is not nullable the compiler warns too |
| `ForbiddenAnnotation` | A banned annotation, resolved through imports, aliases and Kotlin's default imports | An annotation reached through a `typealias` |
| `VarCouldBeVal` | A local or private `var` no code of the file writes to | One that shares its name with a variable that is written, or a public `var` of a private class |
| `BooleanPropertyNaming` | A property typed `Boolean`, or whose value is a literal, a comparison, `in`, `is`, `!`, `&&` or `\|\|` | A property whose value is a call (`val empty = text.isEmpty()`) |
| `UnnecessaryLet` | `x?.let { it.y() }`, a `let` on a plain name that uses it at most once, and a safe `let` that ignores its value and whose result nothing reads | A plain `let` on a longer receiver |
| `RedundantSuspendModifier` | A `suspend` function that makes no call | One that calls only functions that do not suspend |
| `SuspendFunWithFlowReturnType` | A `suspend` function with a written `Flow` type | An inferred return type |
| `UnusedPrivateMember`, `UnusedPrivateProperty`, `UnusedParameter` | A name that occurs nowhere else in its scope | A name another declaration shares |

Not built:

| Rule | Why |
|------|-----|
| `UnsafeCast`, `UnnecessaryNotNullOperator` | The Kotlin compiler warns about both itself |
| `CanBeNonNullable` | Needs the types of every use of the parameter |

## The grammar

detekt's rules read the tree of tree-sitter-kotlin-ng, which reads `open`, `by`, `inline` and the other
soft keywords as keywords everywhere; `src/soft_keywords.rs` hides those that are names before parsing.
Two of its misreadings remain, and the rules allow for them: the body of a class after `: Base by value {`
comes out as a lambda, and `call<Type>(x)` as two comparisons.

ktlint's rules that depend on structure read `src/rules/psi` instead, a parser that gives the shape of
Kotlin's own compiler. It says no to a file that is not valid Kotlin, on which these rules stay quiet, as
ktlint reports the syntax error and nothing else.

# ktlint

The rules were compared with ktlint 1.8.0 finding by finding, by line and column
(`scripts/compare.mjs`). These rules are left to the optional jar:

| Rule | Why |
|------|-----|
| `trailing-comma-on-call-site`, `trailing-comma-on-declaration-site` | The preset turns them off |
| `expression-operand-wrapping` | Experimental, off by default |
| `condition-wrapping`, `discouraged-comment-location` | They report nothing themselves |

Settings of ktlint this linter does not read, as the preset sets none of them:

- `ij_formatter_tags_enabled` with its `@formatter:off` comments
- `indent_style = tab`
- `ktlint_function_signature_*`
- `ij_kotlin_imports_layout` other than the default
- `ktlint_standard = disabled`, which turns off all rules at once
