export const CASES = [
  {
    name: "misordered options are reported and fixed",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  name: "App",\n  data() {\n    return {};\n  },\n  props: {\n    foo: String\n  },\n  components: {}\n};\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "side effects only get a suggestion",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  data() {\n    return {};\n  },\n  name: foo(),\n};\n</script>\n\n<template>\n  <div />\n</template>\n"
  },
  {
    name: "ordered options pass",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  name: "App",\n  props: {},\n  data() {\n    return {};\n  },\n  methods: {}\n};\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "defineOptions is checked",
    filename: "Case.vue",
    code: '<script setup lang="ts">\ndefineOptions({\n  inheritAttrs: false,\n  name: "App"\n});\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "a custom order applies",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  data() {\n    return {};\n  },\n  name: "App"\n};\n</script>\n\n<template>\n  <div />\n</template>\n',
    options: [
      {
        order: ["data", "name"]
      }
    ]
  },
  {
    name: "lifecycle hooks after methods",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  methods: {},\n  mounted() {},\n  created() {}\n};\n</script>\n\n<template>\n  <div />\n</template>\n"
  }
];
