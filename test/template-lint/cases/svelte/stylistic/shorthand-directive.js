export const CASES = [
  {
    name: "bind, class and style directives become shorthand",
    code: "<script>\n  let value = '';\n  let active = false;\n  let color = 'red';\n</script>\n\n<input bind:value={value} class:active={active} style:color={color} style:width=\"{color}\" />\n"
  },
  {
    name: "shorthand and other kinds pass",
    code: "<script>\n  let value = '';\n  let other = false;\n  function handler() {}\n</script>\n\n<input bind:value class:active={other} on:click={handler} style:color={value} />\n"
  },
  {
    name: "never prefers the regular form",
    options: [{ prefer: "never" }],
    code: "<script>\n  let value = '';\n  let color = 'red';\n</script>\n\n<input bind:value class:value style:color />\n"
  }
];
