export const CASES = [
  {
    name: "multiple and spread slot args are reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  render(h) {\n    const slot = this.$scopedSlots.default;\n    this.$slots.foo(a, b);\n    this.$scopedSlots.bar(...args);\n    slot(x, y);\n    return h("div");\n  }\n};\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "a single argument passes",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  render(h) {\n    this.$slots.foo(a);\n    return h("div");\n  }\n};\n</script>\n\n<template>\n  <div />\n</template>\n'
  }
];
