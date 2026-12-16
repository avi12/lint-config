export const CASES = [
  {
    name: "reports nothing on a component",
    code: "<script>\n  let value = 1;\n</script>\n\n<!-- eslint-disable -->\n<p>{value}</p>\n"
  },
  {
    name: "reports nothing on a svelte module",
    filename: "Case.svelte.js",
    code: "export const value = 1;\n"
  }
];
