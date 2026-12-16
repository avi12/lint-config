export const CASES = [
  {
    name: "an object data is reported and wrapped",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  data: {\n    count: 0\n  }\n};\n</script>\n"
  },
  {
    name: "parentheses are wrapped too",
    filename: "Case.vue",
    code: '<script>\nVue.component("a", {\n  data: ({ count: 0 })\n});\n</script>\n'
  },
  {
    name: "function data passes",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  data() {\n    return {};\n  }\n};\nnew Vue({ data: {} });\n</script>\n"
  }
];
