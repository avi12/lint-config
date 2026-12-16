export const CASES = [
  {
    name: "two components are reported",
    filename: "Case.vue",
    code: '<script>\nVue.component("A", {});\nVue.component("B", {});\nexport default {};\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "mixins do not count",
    filename: "Case.vue",
    code: "<script>\nVue.mixin({});\nexport default {};\n</script>\n\n<template>\n  <div />\n</template>\n"
  },
  {
    name: "one component passes",
    filename: "Case.vue",
    code: "<script>\nexport default {};\n</script>\n\n<template>\n  <div />\n</template>\n"
  }
];
