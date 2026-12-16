export const CASES = [
  {
    name: "an object data is reported and wrapped in a function",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  data: {\n    count: 0\n  }\n};\n</script>\n"
  },
  {
    name: "parentheses around the object are kept inside the function",
    filename: "Case.vue",
    code: "<script>\nnew Vue({\n  data: ({ count: 0 })\n});\n</script>\n"
  },
  {
    name: "function, arrow and identifier data are allowed",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  data() {\n    return {};\n  }\n};\nVue.component("a", { data: () => ({}) });\nVue.component("b", { data: factory });\n</script>\n'
  }
];
