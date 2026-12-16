export const CASES = [
  {
    name: "literals in reactive statements are reported",
    code: '<script>\n  $: foo = "foo";\n  $: list = [];\n  $: map = {};\n  $: count = 1;\n</script>\n\n<p>{foo}{list}{map}{count}</p>\n'
  },
  {
    name: "non-empty and computed values pass",
    code: "<script>\n  let base = 1;\n  $: list = [base];\n  $: map = { base };\n  $: sum = base + 1;\n</script>\n\n<p>{list}{map}{sum}</p>\n"
  }
];
