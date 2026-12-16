export const CASES = [
  {
    name: "computed properties without a return are reported",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  computed: {\n    foo() {\n      if (ok) {\n        return 1;\n      }\n    },\n    bar: {\n      get() {\n        console.log(1);\n      }\n    },\n    baz() {\n      return;\n    }\n  }\n};\n</script>\n"
  },
  {
    name: "computed functions without a return are reported",
    filename: "Case.vue",
    code: '<script setup>\nimport { computed } from "vue";\nconst foo = computed(() => {\n  console.log(1);\n});\nconst bar = computed({\n  get: function () {}\n});\n</script>\n'
  },
  {
    name: "treatUndefinedAsUnspecified false allows an empty return",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  computed: {\n    baz() {\n      return;\n    }\n  }\n};\n</script>\n",
    options: [{ treatUndefinedAsUnspecified: false }]
  },
  {
    name: "returning computed properties pass",
    filename: "Case.vue",
    code: '<script setup>\nimport { computed } from "vue";\nconst foo = computed(() => 1);\nconst bar = computed(() => {\n  for (;;) {\n    return 2;\n  }\n});\n</script>\n'
  }
];
