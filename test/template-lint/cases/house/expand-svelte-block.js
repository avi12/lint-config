export const CASES = [
  {
    name: "an if block written on one line is expanded",
    code: '<script lang="ts">\n  let isOn = $state(true);\n</script>\n\n{#if isOn}<p>on</p>{/if}\n'
  },
  {
    name: "an expanded if block passes",
    code: '<script lang="ts">\n  let isOn = $state(true);\n</script>\n\n{#if isOn}\n  <p>on</p>\n{/if}\n'
  }
];
