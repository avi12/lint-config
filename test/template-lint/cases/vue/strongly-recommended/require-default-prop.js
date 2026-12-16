export const CASES = [
  {
    name: "props without defaults are reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  props: {\n    a: String,\n    b: { type: Number },\n    c: { type: Number, required: true },\n    d: { type: String, default: "x" },\n    e: Boolean,\n    f: { type: [Boolean] },\n    [key]: String,\n    g: someFactory()\n  }\n};\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "type props without withDefaults are not checked",
    filename: "Case.vue",
    code: '<script setup lang="ts">\ndefineProps<{ a?: string; b: number }>();\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "withDefaults gaps are reported",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nwithDefaults(defineProps<{ a?: string; b?: string; c?: boolean; d?: number }>(), {\n  a: "x"\n});\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "props destructure defaults",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nconst { a = 1, b } = defineProps<{ a?: number; b?: string }>();\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "runtime defineProps",
    filename: "Case.vue",
    code: '<script setup lang="ts">\ndefineProps({\n  a: String,\n  b: { type: String, default: "" }\n});\n</script>\n\n<template>\n  <div />\n</template>\n'
  }
];
