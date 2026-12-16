export const CASES = [
  {
    name: "an unused named import in a Svelte instance script is removed",
    code: '<script lang="ts">\n  import { foo } from "./foo";\n  import { bar } from "./bar";\n\n  console.log(bar);\n</script>\n'
  },
  {
    name: "an import used in the Svelte template is kept",
    code: '<script lang="ts">\n  import Button from "./Button.svelte";\n  import { label } from "./label";\n</script>\n\n<Button>{label}</Button>\n'
  },
  {
    name: "a store import used through $ is kept",
    code: '<script lang="ts">\n  import { count } from "./stores";\n</script>\n\n<p>{$count}</p>\n'
  },
  {
    name: "one of several specifiers is removed",
    code: '<script lang="ts">\n  import { first, second, third } from "./x";\n\n  console.log(first, third);\n</script>\n'
  },
  {
    name: "the last specifier is removed",
    code: '<script lang="ts">\n  import { first, second } from "./x";\n\n  console.log(first);\n</script>\n'
  },
  {
    name: "a lone named specifier after a default is removed with its braces",
    code: '<script lang="ts">\n  import main, { extra } from "./x";\n\n  console.log(main);\n</script>\n'
  },
  {
    name: "an unused default before named specifiers is removed",
    code: '<script lang="ts">\n  import main, { extra } from "./x";\n\n  console.log(extra);\n</script>\n'
  },
  {
    name: "default, namespace and all unused specifiers are reported",
    code: '<script lang="ts">\n  import main from "./main";\n  import * as space from "./space";\n  import { a, b } from "./ab";\n  const kept = 1;\n</script>\n\n<p>{kept}</p>\n'
  },
  {
    name: "type-only imports used as types are kept and unused ones removed",
    code: '<script lang="ts">\n  import type { Used, Unused } from "./types";\n  import { type Other } from "./other";\n\n  const value: Used = 1;\n</script>\n\n<p>{value}</p>\n'
  },
  {
    name: "a value import used only in typeof is not reported",
    code: '<script lang="ts">\n  import { config } from "./config";\n\n  let copy: typeof config | undefined;\n</script>\n\n<p>{copy}</p>\n'
  },
  {
    name: "an import referenced from JSDoc is kept",
    code: '<script lang="ts">\n  import { Thing } from "./thing";\n\n  /** @see Thing */\n  const value = 1;\n</script>\n\n<p>{value}</p>\n'
  },
  {
    name: "comments around a removed declaration",
    code: '<script lang="ts">\n  // leading comment\n  import { gone } from "./gone";\n  /* block */ import { kept } from "./kept";\n  import { alsoGone } from "./also"; // trailing\n\n\n  console.log(kept);\n</script>\n'
  },
  {
    name: "module script and instance script imports",
    code: '<script lang="ts" module>\n  import { moduleUnused } from "./m";\n  import { moduleUsed } from "./m2";\n</script>\n\n<script lang="ts">\n  import { instanceUnused } from "./i";\n</script>\n\n<p>{moduleUsed}</p>\n'
  },
  {
    name: "an export of an import keeps it",
    filename: "Case.svelte.ts",
    code: 'import { shared } from "./shared";\nimport { unused } from "./unused";\n\nexport { shared };\n'
  },
  {
    name: "a svelte.js module",
    filename: "Case.svelte.js",
    code: 'import { a, b } from "./ab";\nimport c from "./c";\n\nexport const value = $state(a);\n'
  },
  {
    name: "Vue script setup imports used in the template are kept",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nimport MyButton from "./MyButton.vue";\nimport { label, unused } from "./label";\n</script>\n\n<template>\n  <my-button>{{ label }}</my-button>\n</template>\n'
  },
  {
    name: "Vue type-only and namespace imports",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nimport type { Props, Extra } from "./types";\nimport * as helpers from "./helpers";\nimport def from "./def";\n\nconst props = defineProps<Props>();\n</script>\n\n<template>\n  <p>{{ props }}</p>\n</template>\n'
  },
  {
    name: "Vue whole declarations with comments",
    filename: "Case.vue",
    code: '<script setup lang="ts">\n// first\nimport { one } from "./one";\n\n/* second */\nimport { two, three } from "./two";\nimport four from "./four";\n</script>\n\n<template>\n  <p :title="three">{{ four }}</p>\n</template>\n'
  },
  {
    name: "Vue options script",
    filename: "Case.vue",
    code: '<script lang="ts">\nimport { defineComponent } from "vue";\nimport { unused } from "./unused";\n\nexport default defineComponent({});\n</script>\n\n<template>\n  <p>hi</p>\n</template>\n'
  }
];
