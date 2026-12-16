export const CASES = [
  {
    name: "an untyped dispatcher is left alone on Svelte 5",
    code: '<script lang="ts">\n  import { createEventDispatcher } from "svelte";\n  const dispatch = createEventDispatcher();\n</script>\n\n<button on:click={() => dispatch("go")}>go</button>\n'
  },
  {
    name: "a typed dispatcher passes",
    code: '<script lang="ts">\n  import { createEventDispatcher } from "svelte";\n  const dispatch = createEventDispatcher<{ go: null }>();\n</script>\n\n<button on:click={() => dispatch("go")}>go</button>\n'
  }
];
