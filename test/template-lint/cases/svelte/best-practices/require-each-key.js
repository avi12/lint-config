export const CASES = [
  {
    name: "unkeyed each blocks are reported",
    code: '<script lang="ts">\n  const items = [{ id: 1 }];\n</script>\n\n{#each items as item}\n  <p>{item.id}</p>\n{/each}\n{#each items as item, i}\n  <p>{item.id}{i}</p>\n{/each}\n'
  },
  {
    name: "keyed and context-free each blocks pass",
    code: '<script lang="ts">\n  const items = [{ id: 1 }];\n</script>\n\n{#each items as item (item.id)}\n  <p>{item.id}</p>\n{/each}\n{#each items}\n  <p>row</p>\n{/each}\n'
  }
];
