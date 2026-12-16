export const CASES = [
  {
    name: "a debug tag is reported",
    code: '<script lang="ts">\n  let count = $state(0);\n</script>\n\n{@debug count}\n<p>{count}</p>\n'
  },
  {
    name: "a debug tag with no arguments is reported",
    code: "{@debug}\n<p>hi</p>\n"
  },
  {
    name: "no debug tag passes",
    code: "<p>hi</p>\n"
  }
];
