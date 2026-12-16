export const CASES = [
  {
    name: "a key not using each variables is reported",
    code: '<script lang="ts">\n  const items = [{ id: 1 }];\n  const other = 1;\n</script>\n\n{#each items as item (other)}\n  <p>{item.id}</p>\n{/each}\n{#each items as item, i (items.length)}\n  <p>{item.id}{i}</p>\n{/each}\n'
  },
  {
    name: "keys using the item or index pass",
    code: '<script lang="ts">\n  const items = [{ id: 1 }];\n</script>\n\n{#each items as item (item.id)}\n  <p>{item.id}</p>\n{/each}\n{#each items as { id }, i (i)}\n  <p>{id}</p>\n{/each}\n'
  }
];
