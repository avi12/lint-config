export const CASES = [
  {
    name: "reactive statements over immutable values are reported",
    code: '<script>\n  import { value } from "./value.js";\n  const immutableLiteral = 1;\n  const handler = () => {};\n  $: doubled = immutableLiteral * 2;\n  $: { console.log(value, handler); }\n  $: plain = 2;\n</script>\n\n<p>{doubled}{plain}</p>\n'
  },
  {
    name: "reactive statements over mutable values pass",
    code: '<script>\n  export let prop = 1;\n  let count = 0;\n  let object = { a: 1 };\n  let list = [1];\n  let bound = "";\n  $: a = prop * 2;\n  $: b = count * 2;\n  $: c = object.a;\n  $: d = list.length;\n  $: e = bound;\n  $: f = $$props;\n  function increment() {\n    count += 1;\n    object.a = 2;\n  }\n</script>\n\n<input bind:value={bound} />\n{#each list as item}\n  <input bind:value={item} />\n{/each}\n<button on:click={increment}>{a}{b}{c}{d}{e}{f}</button>\n'
  }
];
