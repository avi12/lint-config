export const CASES = [
  {
    name: "svelte/internal imports and exports are reported",
    code: '<script lang="ts">\n  import { noop } from "svelte/internal";\n  import { ok } from "svelte/internal/client";\n  export * from "svelte/internal";\n  export { run } from "svelte/internal/server";\n  const loaded = import("svelte/internal");\n</script>\n\n<p>{noop}{ok}{loaded}</p>\n'
  },
  {
    name: "public svelte modules pass",
    code: '<script lang="ts">\n  import { onMount } from "svelte";\n  import { writable } from "svelte/store";\n  import { internalThing } from "svelte/internalish";\n  onMount(() => {});\n</script>\n\n<p>{writable}{internalThing}</p>\n'
  }
];
