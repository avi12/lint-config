export const CASES = [
  {
    name: "reserved names in options are reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  name: "div",\n  components: {\n    Button: {},\n    font: {},\n    "annotation-xml": {}\n  }\n};\n</script>\n'
  },
  {
    name: "Vue.component with a reserved name is reported",
    filename: "Case.vue",
    code: '<script>\nVue.component("Section", {});\nVue.component("my-thing", {});\n</script>\n'
  },
  {
    name: "built-in components are reserved only when asked",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  components: {\n    transition: {},\n    Teleport: {}\n  }\n};\n</script>\n",
    options: [
      {
        disallowVueBuiltInComponents: true,
        disallowVue3BuiltInComponents: true
      }
    ]
  },
  {
    name: "htmlElementCaseSensitive allows capitalized names",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  name: "Button"\n};\n</script>\n',
    options: [{ htmlElementCaseSensitive: true }]
  },
  {
    name: "defineOptions name is checked",
    filename: "Case.vue",
    code: '<script setup>\ndefineOptions({ name: "table" });\n</script>\n'
  },
  {
    name: "ordinary names pass",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  name: "MyButton",\n  components: { TodoItem: {} }\n};\n</script>\n'
  }
];
