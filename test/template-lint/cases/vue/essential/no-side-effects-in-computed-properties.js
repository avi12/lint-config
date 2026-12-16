export const CASES = [
  {
    name: "mutations in computed properties are reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  computed: {\n    foo() {\n      this.count++;\n      this.list.push(1);\n      this.$set(this.obj, "a", 1);\n      Vue.set(this.obj, "b", 2);\n      return this.count;\n    },\n    bar: {\n      get() {\n        this.value = 1;\n        return 1;\n      }\n    }\n  }\n};\n</script>\n'
  },
  {
    name: "mutations in computed functions are reported",
    filename: "Case.vue",
    code: '<script setup>\nimport { computed, ref } from "vue";\nconst list = ref([]);\nconst state = { count: 0 };\nconst sorted = computed(() => list.value.sort());\nconst next = computed(() => {\n  state.count++;\n  return state.count;\n});\n</script>\n'
  },
  {
    name: "setup functions are checked",
    filename: "Case.vue",
    code: '<script>\nimport { computed } from "vue";\nexport default {\n  setup() {\n    const items = [];\n    const first = computed(() => items.pop());\n    return { first };\n  }\n};\n</script>\n'
  },
  {
    name: "reads pass",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  computed: {\n    foo() {\n      return this.list.slice().sort();\n    }\n  }\n};\n</script>\n"
  }
];
