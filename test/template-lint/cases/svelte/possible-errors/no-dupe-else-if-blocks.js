export const CASES = [
  {
    name: "duplicate and covered else-if conditions are reported",
    code: '<script lang="ts">\n  let a = $state(false);\n  let b = $state(false);\n  let c = $state(false);\n</script>\n\n{#if a}\n  1\n{:else if a}\n  2\n{/if}\n{#if a || b}\n  1\n{:else if b}\n  2\n{/if}\n{#if a && b}\n  1\n{:else if b && a}\n  2\n{/if}\n{#if a}\n  1\n{:else if b && a && c}\n  2\n{/if}\n'
  },
  {
    name: "distinct conditions pass",
    code: '<script lang="ts">\n  let a = $state(false);\n  let b = $state(false);\n</script>\n\n{#if a}\n  1\n{:else if b}\n  2\n{:else}\n  3\n{/if}\n'
  }
];
