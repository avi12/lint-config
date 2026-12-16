const TERNARY_BAN = {
  selector:
    "SvelteMustacheTag:not([parent.type='SvelteAttribute']):not([parent.type='SvelteStyleDirective']) > ConditionalExpression",
  message: "Do not use a ternary in a template tag - use an {#if}/{:else} block instead."
};

export const CASES = [
  {
    name: "a ternary in a text tag is reported",
    code: '<script lang="ts">\n  let isOn = $state(true);\n</script>\n\n<p>{isOn ? "on" : "off"}</p>\n',
    options: [TERNARY_BAN]
  },
  {
    name: "a ternary in an attribute is allowed",
    code: '<script lang="ts">\n  let isOn = $state(true);\n</script>\n\n<p class={isOn ? "on" : "off"}>x</p>\n',
    options: [TERNARY_BAN]
  },
  {
    name: "a ternary in a style directive is allowed",
    code: '<script lang="ts">\n  let isOn = $state(true);\n</script>\n\n<p style:color={isOn ? "red" : "blue"}>x</p>\n',
    options: [TERNARY_BAN]
  },
  {
    name: "a bare string selector uses the default message",
    code: "<script>\n  debugger;\n</script>\n",
    options: ["DebuggerStatement"]
  }
];
