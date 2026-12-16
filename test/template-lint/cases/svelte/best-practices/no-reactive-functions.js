export const CASES = [
  {
    name: "an arrow function in a reactive statement is reported",
    code: "<script>\n  $: arrow = () => {};\n  $: fn = function () {};\n</script>\n\n<button on:click={arrow}>{fn}</button>\n"
  },
  {
    name: "a reactive statement without a function passes",
    code: "<script>\n  let count = 0;\n  $: doubled = count * 2;\n</script>\n\n<p>{doubled}</p>\n"
  }
];
