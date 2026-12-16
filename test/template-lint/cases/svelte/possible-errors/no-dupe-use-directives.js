export const CASES = [
  {
    name: "identical use: directives are reported",
    code: '<script lang="ts">\n  function action(node: HTMLElement, value?: number) {}\n</script>\n\n<div use:action use:action></div>\n<div use:action={1} use:action={1} use:action={2}></div>\n'
  },
  {
    name: "different actions pass",
    code: '<script lang="ts">\n  function action(node: HTMLElement) {}\n  function other(node: HTMLElement) {}\n</script>\n\n<div use:action use:other></div>\n'
  }
];
