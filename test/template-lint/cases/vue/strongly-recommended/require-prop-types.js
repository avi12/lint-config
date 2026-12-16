export const CASES = [
  {
    name: "props without types are reported",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  props: {\n    a: {},\n    b: { type: [] },\n    c: { type: String },\n    d: { validator: () => true },\n    e: String,\n    f: () => {}\n  }\n};\n</script>\n\n<template>\n  <div />\n</template>\n"
  },
  {
    name: "array props are reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  props: ["a", "b"]\n};\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "defineProps and defineModel",
    filename: "Case.vue",
    code: '<script setup lang="ts">\ndefineProps(["x"]);\nconst model = defineModel();\nconst other = defineModel("other", {});\nconst typed = defineModel<string>("typed");\nconst fine = defineModel("fine", { type: String });\n</script>\n\n<template>\n  <div />\n</template>\n'
  }
];
