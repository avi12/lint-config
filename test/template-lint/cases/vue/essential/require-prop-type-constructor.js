export const CASES = [
  {
    name: "string types are reported and fixed",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  props: {\n    a: "String",\n    b: { type: "Number" },\n    c: ["Boolean", Array],\n    d: `Object`,\n    e: 1 + 1,\n    f: null\n  }\n};\n</script>\n'
  },
  {
    name: "defineProps is checked",
    filename: "Case.vue",
    code: '<script setup>\ndefineProps({ a: { type: "String" } });\n</script>\n'
  },
  {
    name: "constructors pass",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  props: {\n    a: String,\n    b: { type: [Number, null] }\n  }\n};\n</script>\n"
  }
];
