export const CASES = [
  {
    name: "a model definition is reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  model: {\n    prop: "checked",\n    event: "change"\n  }\n};\n</script>\n'
  },
  {
    name: "with allowVue3Compat a non-compatible model is reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  model: {\n    prop: "checked",\n    event: "change"\n  }\n};\n</script>\n',
    options: [{ allowVue3Compat: true }]
  },
  {
    name: "with allowVue3Compat a compatible model is allowed",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  model: {\n    prop: "modelValue",\n    event: "update:modelValue"\n  }\n};\n</script>\n',
    options: [{ allowVue3Compat: true }]
  },
  {
    name: "a non-object model is allowed",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  model: config\n};\n</script>\n"
  }
];
