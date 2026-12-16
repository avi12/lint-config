export const CASES = [
  {
    name: "snake_case props are reported",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  props: {\n    great_prop: String,\n    goodProp: String\n  }\n};\n</script>\n\n<template>\n  <div />\n</template>\n"
  },
  {
    name: "array props and defineProps are checked",
    filename: "Case.vue",
    code: '<script setup lang="ts">\ndefineProps(["bad_name", "goodName"]);\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "type props are checked",
    filename: "Case.vue",
    code: '<script setup lang="ts">\ndefineProps<{ bad_one: string; good: number }>();\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "snake_case option",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  props: ["camelProp", "snake_prop"]\n};\n</script>\n\n<template>\n  <div />\n</template>\n',
    options: ["snake_case"]
  },
  {
    name: "ignoreProps applies",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  props: ["ignored_prop", "other_prop"]\n};\n</script>\n\n<template>\n  <div />\n</template>\n',
    options: [
      "camelCase",
      {
        ignoreProps: ["ignored_prop"]
      }
    ]
  }
];
