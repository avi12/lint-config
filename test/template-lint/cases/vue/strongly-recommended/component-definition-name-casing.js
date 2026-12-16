export const CASES = [
  {
    name: "kebab names are reported and fixed",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  name: "my-component"\n};\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "Vue.component names are checked",
    filename: "Case.vue",
    code: '<script>\nVue.component("my-comp", {});\nVue.component("Fine", {});\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "kebab-case option",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  name: "MyComponent"\n};\n</script>\n\n<template>\n  <div />\n</template>\n',
    options: ["kebab-case"]
  },
  {
    name: "defineOptions name is checked",
    filename: "Case.vue",
    code: '<script setup lang="ts">\ndefineOptions({ name: "foo-bar" });\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "PascalCase passes",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  name: "MyComponent"\n};\n</script>\n\n<template>\n  <div />\n</template>\n'
  }
];
