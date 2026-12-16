export const CASES = [
  {
    name: "a parameterless children snippet is reported",
    code: '<script lang="ts">\n  import Child from "./Child.svelte";\n</script>\n\n<Child>\n  {#snippet children()}\n    <p>hi</p>\n  {/snippet}\n</Child>\n'
  },
  {
    name: "a children snippet with parameters and other snippets pass",
    code: '<script lang="ts">\n  import Child from "./Child.svelte";\n</script>\n\n<Child>\n  {#snippet children(item)}\n    <p>{item}</p>\n  {/snippet}\n  {#snippet header()}\n    <p>head</p>\n  {/snippet}\n</Child>\n\n{#snippet children()}\n  <p>top level</p>\n{/snippet}\n'
  }
];
