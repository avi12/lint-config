# Detekt rules that need types

The lint gate always ran detekt 1.23.8 with its own jar as the classpath, so its type-bound rules did
fire. This linter has no types. Each rule below is decided from one file's syntax and stays quiet when
that is not enough: a miss is possible, a finding detekt would not make is a bug.

`scripts/compare.mjs` runs detekt the same way (one run, `--classpath`, `--build-upon-default-config`).
Without the classpath these rules are silent, which once made them look unnecessary.

| Rule | What is reported | What is missed |
|------|------------------|----------------|
| `UnsafeCallOnNullableType` | Every `!!` outside tests. detekt, with no project classpath, reports only a value it can prove nullable, so this reports more than it did (a platform type, a value from a library it cannot resolve) | Nothing |
| `ForbiddenAnnotation` | A banned annotation, resolved through imports, aliases and Kotlin's default imports | An annotation reached through a `typealias` |
| `VarCouldBeVal` | A local or private `var` no code of the file writes to | One that shares its name with a variable that is written, or a public `var` of a private class |
| `BooleanPropertyNaming` | A property typed `Boolean`, or whose value is a literal, a comparison, `in`, `is`, `!`, `&&` or `\|\|` | A property whose value is a call (`val empty = text.isEmpty()`) |
| `UnnecessaryLet` | `x?.let { it.y() }`, a `let` on a plain name that uses it at most once, and a safe `let` that ignores its value and whose result nothing reads | A plain `let` on a longer receiver |
| `RedundantSuspendModifier` | A `suspend` function that makes no call | One that calls only functions that do not suspend |
| `SuspendFunWithFlowReturnType` | A `suspend` function with a written `Flow` type | An inferred return type |
| `UnusedPrivateMember` | A private function no reference of the file names; among private functions of one name, one that no call fits by the number and names of its arguments | A `private operator`; an overload some call fits by number but not by type. detekt also reports used functions here when it cannot resolve the call (all 23 misses on the foreign code) |
| `UnusedPrivateProperty` | As detekt, which goes by names alone | Nothing known |
| `UnusedParameter` | A name that occurs nowhere else in its scope | A name another declaration shares |

`ForbiddenVoid`, `HasPlatformType` and `SleepInsteadOfDelay` are not built.

## The grammar

Most of detekt's rules read the tree of tree-sitter-kotlin-ng, which misreads some valid Kotlin. `src/grammar`
rewrites what it can before parsing, one character for another, so that every offset still fits the real text:

- `open`, `by`, `set` and the other soft keywords where they are names, and names such as `in1`
- a primary constructor with several modifiers on the line after its class name
- a class body after `: Base by value {`
- `const`, `actual`, `expect`, `operator` and the `data` of an object right after an annotation at the top of a file
- a class body whose last member shares its line with the closing brace: `class Door { val size = 1 }`
- strings with an interpolation prefix (`$$"..."`)

A line break may be gone from the copy, so the line of a node comes from `SourceFile::row_of`, never from the tree.
Of 2389 foreign files 36 did not parse whole before, 12 do not now. Still misread: `call<Type>(x)` as two comparisons,
which the rules allow for; `enum class` and `annotation class` right after an annotation at the top of a file; some declarations there after two
annotations or more (`@Api @Beta const val SIZE = 1`, `@Api("x") @Beta("y") class Door`), whose rules mostly stay quiet;
a last member that touches the closing brace (`{val size = 1}`); a comment
between two annotations; an annotated accessor of a property without a type or value; the guard of a `when` branch; and
number literals with `__`.

`UndocumentedPublicClass`, `UndocumentedPublicFunction`, `UnusedPrivateMember`, `UnusedPrivateProperty` and
`LateinitUsage` do not depend on it: they read the compiler-shaped tree below.

A Kotlin script (`.kts`) is held to ktlint's rules alone: detekt with a classpath crashes on one.

ktlint's rules that depend on structure, and the detekt rules just named, read `src/rules/psi` instead, a parser that
gives the shape of Kotlin's own compiler. It says no to a file that is not valid Kotlin, on which these rules stay quiet,
as ktlint reports the syntax error and nothing else.

# ktlint

The rules were compared with ktlint 1.8.0 finding by finding, by line and column
(`scripts/compare.mjs`). These rules are not built:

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

# Detekt potential-bugs and exceptions rules (`src/rules/detekt_bugs`)

These read the compiler-shaped tree, so a file that does not parse is left alone. A type is known when it is written,
or comes from a literal, a library factory such as `listOf`, a constructor or a member of a class of the same file.
A name the file declares or imports for something else is not trusted. This section replaces the earlier entries that
left `UnsafeCast` and `UnnecessaryNotNullOperator` to the compiler.

| Rule | What is reported | What is missed |
|------|------------------|----------------|
| `AvoidReferentialEquality` | `===` and `!==` whose left side is a `String` (or another scalar the config forbids) | A left side of unknown type, smart casts, patterns for types other than `kotlin.*` scalars |
| `DoubleMutabilityForCollection` | A `var` typed, or started as, a mutable collection | A type from `by`, an `if` or a function of the file; constructor calls such as `ArrayList()`, which detekt does not report either |
| `IgnoredReturnValue` | A discarded call of a same-file function marked by a `CheckResult` annotation the file declares or returning `Sequence`, and discarded sequence chains | Calls in lambdas (other than sequence chains), on other receivers or under a supertype; functions of other files; `Flow` and `Stream` |
| `MapGetWithNotNullAssertionOperator` | `m[k]!!` and `m.get(k)!!` where `m` is typed `Map` | A map of unknown type |
| `UnnecessaryNotNullOperator`, `UnnecessarySafeCall` | A receiver that is a literal, `this`, or typed non-null | Smart casts, the result of another `!!` or function call, a member name a lambda receiver could take |
| `UnsafeCast` | Between scalars, `null` to a non-null type, and two unrelated top-level classes of the file | Interfaces, nested classes, a superclass from another file, other library types |
| `UnusedUnaryOperator` | A statement starting with `+` or `-` on a number | Other operand types; any file that declares `unaryPlus` or `unaryMinus` |
| `UselessPostfixExpression` | `x = x++`, and `return x++` of a local `var` | `return` of anything that is not a local `var` |
| `ReturnFromFinally` | As detekt | Nothing known |

Not built:

| Rule | Why |
|------|-----|
| `HasPlatformType` | A platform type comes from a Java declaration on detekt's classpath. The gate passes no JDK, and detekt 1.23.8 reports nothing for calls such as `System.getProperty`, so syntax proves no case |

## Coroutines, naming and performance (`src/rules/detekt_rest`)

Checked against the jar with probe files. These rules stay quiet on a file the compiler-shaped parser rejects.
None of them reads `@Suppress`, like the other detekt rules here.

| Rule | What is reported | What is missed |
|------|------------------|----------------|
| `InjectDispatcher` | `Dispatchers.IO` and the like outside parameter defaults, with `Dispatchers` imported from kotlinx.coroutines or written in full, or the member itself imported | A dispatcher reached through a variable or an alias |
| `InvalidPackageDeclaration` | Package segments that are not the last folders of the path | A file given as a bare name, without folders |
| `MemberNameEqualsClassName` | As detekt for members; a companion function when its written type, block body or literal value shows it is no factory | A companion function whose inferred type is another class |
| `NoNameShadowing` | A local, lambda parameter or loop variable hiding a local one; `it` hiding `it` between `let`, `also`, `takeIf` and `takeUnless` | `it` in any other function's lambda |
| `ArrayPrimitive` | `Array<Int>` in the type of a parameter, property or function; `arrayOf` or `emptyArray` with a primitive type argument, a declared type, or literals where no type is expected | An `arrayOf` whose element type comes from a variable, a call or the expected type |
| `ForEachOnRange` | As detekt | Nothing known |
| `SpreadOperator` | A spread of anything but a new array or a `vararg` parameter, outside annotations | A spread of a `vararg` property through another name, or of a lowercase function of another object named like a builder |
| `UnnecessaryTemporaryInstantiation` | As detekt: `.toString()` with no space before it, outside another call | Nothing known |

Not built: `SleepInsteadOfDelay`. The gate passes detekt no JDK, so `Thread` does not resolve and the rule never fired,
on `Thread.sleep` in a `suspend` function or in a coroutine builder alike.

# Detekt's idiom rules (`src/rules/detekt_idioms`)

A type counts only when the file proves it: a written standard library type, a literal, a builder such as
`listOf`, or a chain of `filter`, `map`, `sorted`, `toString` and `joinToString` on one of these. Java types
(`ArrayList`, `Runnable`, `Void`) do not resolve in the gate's detekt run, so they never count. A top-level
declaration the grammar cannot read is skipped. None of these rules reads `@Suppress`.

| Rule | What is reported | What is missed |
|------|------------------|----------------|
| `UseCheckNotNull`, `UseRequireNotNull` | As detekt, unless the file declares its own `check` or `require` | Nothing known. A `check(Boolean)` member inherited from another file would be reported wrongly |
| `UseAnyOrNoneInsteadOfFind`, `UnnecessaryFilter`, `RedundantHigherOrderMapUsage` | On a receiver whose type the file proves | Any other receiver, and an implicit one |
| `UseIsNullOrEmpty`, `UseOrEmpty`, `UselessCallOnNotNull` | On a name or literal whose type the file proves | Inferred types, smart casts, members of other files, `filterNotNull` |
| `SafeCast` | As detekt | Nothing known |
| `NestedClassesVisibility` | As detekt | Nothing known |
| `UnnecessaryAbstractClass` | A class with no supertype but `Any` | Every class that inherits |
| `UnnecessaryApply` | A statement in a function, `init` or loop body, on a receiver whose class is declared in the file | Other positions, receivers and members |
| `UnusedPrivateClass` | A name written once in the file, comments aside | A name that also stands in a string or as an extension receiver |
| `ObjectLiteralToLambda` | For a `fun interface` declared in the file | One declared elsewhere, a generic method |
| `CanBeNonNullable` | A property initialized with a literal; a parameter the body asserts with `!!` or `requireNotNull` unconditionally, or ignores when null | Other initializers and getters, and demands inside a lambda or a branch |

Not built: `ForbiddenVoid`. The gate passes detekt no JDK, so `Void` does not resolve and the rule never fired.

# Compared on other projects

okio, okhttp, ktlint and detekt 1.23.8 itself (2389 files; the jar crashes on `FormattingRule.kt` of detekt), against the
jar run once per project. `UndocumentedPublicClass`, `UndocumentedPublicFunction` and `UnusedPrivateProperty` agree on
every finding. Still different:

- Reported here and not by the jar: `UnsafeCallOnNullableType` on purpose (194 of 216), 8 `let` calls and a few others
  whose types the jar cannot resolve without the project's classpath, and `java.lang.SuppressWarnings` (unresolved
  without a JDK)
- Missed for want of types: `BooleanPropertyNaming`, `CanBeNonNullable`, `UnnecessaryApply`, `UnnecessaryAbstractClass`,
  `VarCouldBeVal`, `UseOrEmpty`
- Missed because the grammar gives up on part of the file: single findings of the complexity rules, `BracesOnIfStatements`
  and `ForbiddenComment`

ktlint agrees on every finding, scripts, files with CRLF line ends and files with a byte order mark included.
