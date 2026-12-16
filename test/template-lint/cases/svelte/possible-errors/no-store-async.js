export const CASES = [
  {
    name: "async store start functions are reported",
    code: '<script lang="ts">\n  import { derived, readable, writable } from "svelte/store";\n\n  const first = writable(0, async () => {});\n  const second = readable(0, async function () {});\n  const third = derived(first, async () => 1);\n</script>\n\n{$first}{$second}{$third}\n'
  },
  {
    name: "sync store functions pass",
    code: '<script lang="ts">\n  import { writable } from "svelte/store";\n\n  const store = writable(0, () => {});\n</script>\n\n{$store}\n'
  },
  {
    name: "a svelte module is checked too",
    filename: "Case.svelte.ts",
    code: 'import { writable } from "svelte/store";\n\nexport const store = writable(0, async () => {});\n'
  }
];
