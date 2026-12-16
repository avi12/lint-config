export const CASES = [
  {
    name: "validators that never return true are reported",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  emits: {\n    a: () => false,\n    b(payload) {\n      if (payload) {\n        return null;\n      }\n    },\n    c: function () {},\n    d: null\n  }\n};\n</script>\n"
  },
  {
    name: "defineEmits validators are checked",
    filename: "Case.vue",
    code: "<script setup>\ndefineEmits({\n  save: (value) => {\n    console.log(value);\n  }\n});\n</script>\n"
  },
  {
    name: "validators that can return true pass",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  emits: {\n    a: (value) => typeof value === "string",\n    b() {\n      return true;\n    }\n  }\n};\n</script>\n'
  }
];
