export const CASES = [
  {
    name: "assignments after a task boundary are reported",
    code: '<script>\n  import { tick } from "svelte";\n  let count = 0;\n  let other = { value: 0 };\n  $: (async () => {\n    await tick();\n    count += 1;\n  })();\n  $: setTimeout(() => {\n    other.value = count;\n  });\n  $: Promise.resolve().then(() => {\n    count = 2;\n  });\n</script>\n\n<p>{count}{other.value}</p>\n'
  },
  {
    name: "a called function that updates after await is reported",
    code: '<script>\n  let count = 0;\n  async function update() {\n    await fetch("x");\n    count = 1;\n  }\n  $: if (count) {\n    update();\n  }\n</script>\n\n<p>{count}</p>\n'
  },
  {
    name: "synchronous reactive assignments pass",
    code: "<script>\n  let count = 0;\n  let doubled = 0;\n  $: doubled = count * 2;\n  $: if (count > 10) {\n    count = 0;\n  }\n</script>\n\n<p>{doubled}</p>\n"
  }
];
