export const CASES = [
  {
    name: "a render without a return is reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  render() {\n    if (ok) {\n      return h("div");\n    }\n  }\n};\n</script>\n'
  },
  {
    name: "an arrow render with a block is checked",
    filename: "Case.vue",
    code: '<script>\nVue.component("a", {\n  render: (h) => {\n    h("div");\n  }\n});\n</script>\n'
  },
  {
    name: "a render that always returns passes",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  render(h) {\n    switch (kind) {\n      case 1:\n        return h("a");\n      default:\n        return h("b");\n    }\n  }\n};\nVue.component("b", { render: (h) => h("div") });\n</script>\n'
  },
  {
    name: "a render that throws or loops forever passes when the last return has a value",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  render(h) {\n    try {\n      return h("a");\n    } finally {\n      cleanup();\n    }\n  }\n};\n</script>\n'
  }
];
