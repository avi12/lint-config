export const CASES = [
  {
    name: "raw store operands are reported and prefixed",
    code: '<script lang="ts">\n  import { writable } from "svelte/store";\n\n  const store = writable(0);\n  let other = writable(false);\n\n  if (store) {\n  }\n  const sum = store + 1;\n  const text = `${store}`;\n  const negated = !other;\n  for (const item of store) {\n  }\n</script>\n\n<p>{store}</p>\n<div class:active={store} {...store} title={store}></div>\n{#if store}\n  yes\n{/if}\n{#each store as item}\n  {item}\n{/each}\n{sum}{text}{negated}\n'
  },
  {
    name: "the $ prefix and component props pass",
    code: '<script lang="ts">\n  import { writable } from "svelte/store";\n  import Child from "./Child.svelte";\n\n  const store = writable(0);\n</script>\n\n<p>{$store}</p>\n<Child value={store} {store} />\n'
  },
  {
    name: "a store declared in the module script is reported and prefixed in the template",
    code: '<script lang="ts" module>\n  import { writable } from "svelte/store";\n\n  export const shared = writable(0);\n</script>\n\n<p>{shared}</p>\n'
  }
];
