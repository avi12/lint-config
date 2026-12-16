export const CASES = [
  {
    name: "refs used as operands are reported and fixed",
    filename: "Case.vue",
    code: '<script setup>\nimport { ref, computed } from "vue";\nconst count = ref(0);\nconst double = computed(() => count * 2);\ncount++;\ncount = 1;\nif (count) {}\nconst text = `${count}`;\nconst other = count.toFixed();\n</script>\n'
  },
  {
    name: "logical and conditional tests are reported",
    filename: "Case.vue",
    code: '<script setup>\nimport { ref } from "vue";\nconst flag = ref(false);\nconst a = flag || 1;\nconst b = flag ? 1 : 2;\n</script>\n'
  },
  {
    name: "emit arguments are reported",
    filename: "Case.vue",
    code: '<script setup>\nimport { ref } from "vue";\nconst emit = defineEmits(["change"]);\nconst value = ref(1);\nemit("change", value);\n</script>\n'
  },
  {
    name: "setup context emit arguments are reported",
    filename: "Case.vue",
    code: '<script>\nimport { ref } from "vue";\nexport default {\n  setup(props, context) {\n    const value = ref(1);\n    context.emit("change", value);\n    return {};\n  }\n};\n</script>\n'
  },
  {
    name: "toRefs and defineModel are tracked",
    filename: "Case.vue",
    code: '<script setup>\nimport { toRefs, reactive } from "vue";\nconst { a } = toRefs(reactive({ a: 1 }));\nconst model = defineModel();\nconst c = a + 1;\nconst d = model + 1;\n</script>\n'
  },
  {
    name: "value access passes",
    filename: "Case.vue",
    code: '<script setup>\nimport { ref } from "vue";\nconst count = ref(0);\nconst double = count.value * 2;\nconst copy = count;\n</script>\n'
  }
];
