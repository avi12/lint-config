export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<script>\nimport { nextTick } from "vue";\nexport default {\n  async mounted() {\n    await nextTick();\n    this.$nextTick(() => {});\n  }\n};\n</script>\n'
  },
  {
    name: "not a function fix",
    filename: "Case.vue",
    code: '<script>\nimport { nextTick } from "vue";\nexport default {\n  async mounted() {\n    await nextTick;\n    this.$nextTick.then(() => {});\n  }\n};\n</script>\n'
  },
  {
    name: "missing await",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  mounted() {\n    this.$nextTick();\n  }\n};\n</script>\n"
  },
  {
    name: "too many",
    filename: "Case.vue",
    code: '<script>\nimport { nextTick as nt } from "vue";\nexport default {\n  mounted() {\n    nt(a, b);\n  }\n};\n</script>\n'
  },
  {
    name: "either",
    filename: "Case.vue",
    code: '<script>\nimport { defineComponent } from "vue";\nexport default defineComponent({\n  async mounted() {\n    await Vue.nextTick(() => {});\n  }\n});\n</script>\n'
  },
  {
    name: "marked component",
    filename: "Case.vue",
    code: "<script>\n// @vue/component\nconst comp = {\n  mounted() {\n    this.$nextTick();\n  }\n};\nexport default comp;\n</script>\n"
  },
  {
    name: "foreign defineComponent ignored",
    filename: "Case.vue",
    code: '<script>\nimport { defineComponent } from "other";\nexport default defineComponent({\n  mounted() {\n    this.$nextTick();\n  }\n});\n</script>\n'
  },
  {
    name: "outside component ignored",
    filename: "Case.vue",
    code: '<script>\nimport { nextTick } from "vue";\nnextTick();\n</script>\n'
  }
];
