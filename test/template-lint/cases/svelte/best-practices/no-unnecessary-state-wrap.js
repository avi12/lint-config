export const CASES = [
  {
    name: "reactive classes wrapped in $state are reported",
    code: '<script lang="ts">\n  import { SvelteSet, SvelteMap as Map2, MediaQuery } from "svelte/reactivity";\n  import * as reactivity from "svelte/reactivity";\n  const set = $state(new SvelteSet());\n  const map = $state(new Map2());\n  const query = $state(new MediaQuery("(width > 600px)"));\n  const date = $state(new reactivity.SvelteDate());\n</script>\n\n<p>{set}{map}{query}{date}</p>\n'
  },
  {
    name: "a reassigned wrap passes with allowReassign",
    options: [{ allowReassign: true }],
    code: '<script lang="ts">\n  import { SvelteSet } from "svelte/reactivity";\n  let set = $state(new SvelteSet());\n  let kept = $state(new SvelteSet());\n  function reset() {\n    set = new SvelteSet();\n  }\n</script>\n\n<button onclick={reset}>{set}{kept}</button>\n'
  },
  {
    name: "additional reactive classes are reported",
    options: [{ additionalReactiveClasses: ["MyReactive"] }],
    code: '<script lang="ts">\n  import { MyReactive } from "./my-reactive.js";\n  const value = $state(new MyReactive());\n  const other = $state(MyReactive());\n</script>\n\n<p>{value}{other}</p>\n'
  },
  {
    name: "plain classes and unwrapped reactive classes pass",
    code: '<script lang="ts">\n  import { SvelteSet } from "svelte/reactivity";\n  const set = new SvelteSet();\n  const plain = $state(new Set());\n</script>\n\n<p>{set}{plain}</p>\n'
  }
];
