export const CASES = [
  {
    name: "identical on: directives are reported",
    code: '<script lang="ts">\n  function handle() {}\n</script>\n\n<button on:click={handle} on:click={handle} on:focus on:focus>x</button>\n'
  },
  {
    name: "different handlers pass",
    code: '<script lang="ts">\n  function handle() {}\n  function other() {}\n</script>\n\n<button on:click={handle} on:click={other}>x</button>\n'
  }
];
