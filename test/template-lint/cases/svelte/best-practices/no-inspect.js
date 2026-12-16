export const CASES = [
  {
    name: "$inspect is reported",
    code: '<script lang="ts">\n  let count = $state(0);\n  $inspect(count);\n</script>\n\n<p>{count}</p>\n'
  },
  {
    name: "$inspect in a svelte module is reported",
    filename: "Case.svelte.ts",
    code: "export const counter = $state({ count: 0 });\n$inspect(counter);\n"
  },
  {
    name: "no $inspect passes",
    code: '<script lang="ts">\n  let count = $state(0);\n</script>\n\n<p>{count}</p>\n'
  }
];
