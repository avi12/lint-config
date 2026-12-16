export const CASES = [
  {
    name: "calling computed values is reported",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  props: { label: String },\n  data() {\n    return { count: 1 };\n  },\n  computed: {\n    total() {\n      return this.count + 1;\n    },\n    name() {\n      return this.label;\n    }\n  },\n  methods: {\n    run() {\n      this.total();\n      this.name();\n    }\n  }\n};\n</script>\n\n<template>\n  <div>{{ total() }}</div>\n</template>\n"
  },
  {
    name: "computed values that return functions pass",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  props: { handler: Function },\n  computed: {\n    fn() {\n      return () => 1;\n    },\n    passThrough() {\n      return this.handler;\n    }\n  },\n  methods: {\n    run() {\n      this.fn();\n      this.passThrough();\n    }\n  }\n};\n</script>\n\n<template>\n  <div>{{ fn() }}</div>\n</template>\n"
  }
];
