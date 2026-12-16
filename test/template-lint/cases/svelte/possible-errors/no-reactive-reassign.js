export const CASES = [
  {
    name: "reassigning a reactive value in legacy mode is reported",
    code: "<script>\n  let value = 0;\n  $: reactive = value * 2;\n  $: list = [value];\n  $: object = { value };\n\n  function change() {\n    reactive = 1;\n    reactive++;\n    list.push(1);\n    object.value = 2;\n    delete object.value;\n    [reactive] = [3];\n    ({ value: reactive } = { value: 4 });\n    for (reactive of [1]) {}\n  }\n</script>\n\n<input bind:value={reactive} />\n<button on:click={change}>{reactive}{list}{object}</button>\n"
  },
  {
    name: "props: false skips property mutations",
    options: [{ props: false }],
    code: "<script>\n  let value = 0;\n  $: object = { value };\n  $: reactive = value;\n\n  function change() {\n    object.value = 2;\n    reactive = 1;\n  }\n</script>\n\n<button on:click={change}>{object}{reactive}</button>\n"
  },
  {
    name: "runes mode is skipped",
    code: '<script lang="ts">\n  let value = $state(0);\n  let reactive = $derived(value * 2);\n</script>\n\n<p>{reactive}</p>\n'
  }
];
