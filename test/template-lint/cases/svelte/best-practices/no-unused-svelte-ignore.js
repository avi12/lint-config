export const CASES = [
  {
    name: "unused and code-less svelte-ignore comments are reported",
    code: '<script lang="ts">\n  let count = $state(0);\n</script>\n\n<!-- svelte-ignore a11y_missing_attribute -->\n<p>{count}</p>\n<!-- svelte-ignore -->\n<p>x</p>\n<!-- svelte-ignore a11y_autofocus, a11y_missing_attribute -->\n<img src="a.png" />\n'
  },
  {
    name: "a used svelte-ignore comment passes",
    code: '<script lang="ts">\n  let count = $state(0);\n</script>\n\n<!-- svelte-ignore a11y_missing_attribute -->\n<img src="a.png" />\n<p>{count}</p>\n'
  },
  {
    name: "a script svelte-ignore comment is checked",
    code: '<script lang="ts">\n  // svelte-ignore state_referenced_locally\n  let count = $state(0);\n  const doubled = count * 2;\n  // svelte-ignore state_referenced_locally\n  const tripled = count * 3;\n</script>\n\n<p>{doubled}{tripled}</p>\n'
  },
  {
    name: "runtime warning ignores pass",
    code: '<script lang="ts">\n  let count = $state(0);\n</script>\n\n<!-- svelte-ignore binding_property_non_reactive -->\n<p>{count}</p>\n'
  },
  {
    name: "a legacy component with unused ignores is reported",
    code: '<script>\n  let count = 0;\n</script>\n\n<!-- svelte-ignore a11y-missing-attribute (note) -->\n<img src="a.png" />\n<!-- svelte-ignore a11y-autofocus -->\n<p>{count}</p>\n<style lang="scss">\n  /* svelte-ignore css-unused-selector */\n  .unused { color: red; }\n</style>\n'
  }
];
