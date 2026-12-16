export const CASES = [
  {
    name: "key and ref props are reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  props: ["key", "ref", "value"]\n};\n</script>\n'
  },
  {
    name: "typed defineProps is checked",
    filename: "Case.vue",
    code: '<script setup lang="ts">\ndefineProps<{ key: string; ref: number; other: boolean }>();\n</script>\n'
  },
  {
    name: "vue 2 reserves more names",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  props: {\n    slotScope: String,\n    class: String\n  }\n};\n</script>\n",
    options: [{ vueVersion: 2 }]
  },
  {
    name: "vue 3 allows class",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  props: { class: String }\n};\n</script>\n"
  }
];
