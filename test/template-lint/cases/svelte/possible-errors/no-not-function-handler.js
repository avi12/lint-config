export const CASES = [
  {
    name: "non-function event handlers are reported",
    code: '<script lang="ts">\n  const handler = { a: 1 };\n  const alias = handler;\n</script>\n\n<button on:click={handler}>1</button>\n<button onclick={alias}>2</button>\n<button on:click={[1]}>3</button>\n<button on:click={"x"}>4</button>\n<button onclick={`x`}>5</button>\n<button on:click={1n}>6</button>\n<button on:click={/x/}>7</button>\n<button on:click={class {}}>8</button>\n<button on:click={true}>9</button>\n'
  },
  {
    name: "functions and null pass",
    code: '<script lang="ts">\n  function handle() {}\n</script>\n\n<button on:click={handle}>1</button>\n<button onclick={() => handle()}>2</button>\n<button on:click={null}>3</button>\n'
  }
];
