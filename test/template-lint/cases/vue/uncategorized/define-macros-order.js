const PRESET = [{ order: ["defineOptions", "defineProps", "defineEmits", "defineSlots"] }];

export const CASES = [
  {
    name: "macros out of order are reported and moved",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nimport { ref } from "vue";\n\nconst emit = defineEmits(["a"]);\nconst props = defineProps<{ a: string }>();\ndefineOptions({ name: "X" });\n</script>\n',
    options: PRESET
  },
  {
    name: "macros below other code are reported",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nconst count = ref(0);\n// the props\nconst props = defineProps({ a: String })\nconst emit = defineEmits(["a"]);\n</script>\n',
    options: PRESET
  },
  {
    name: "ordered macros after imports and types pass",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nimport { ref } from "vue";\ninterface Props {\n  a: string;\n}\ndefineOptions({ name: "X" });\nconst props = withDefaults(defineProps<Props>(), { a: "x" });\nconst emit = defineEmits(["a"]);\nconst slots = defineSlots();\nconst count = ref(0);\n</script>\n',
    options: PRESET
  },
  {
    name: "the default order and defineExposeLast",
    filename: "Case.vue",
    code: '<script setup>\nconst emit = defineEmits(["a"]);\nconst props = defineProps({ a: String });\ndefineExpose({ a: 1 });\nconst model = defineModel();\nconst b = 2;\n</script>\n',
    options: [
      {
        defineExposeLast: true,
        order: ["defineProps", "defineEmits", "defineModel", "definePage"]
      }
    ]
  },
  {
    name: "a file without script setup passes",
    filename: "Case.vue",
    code: "<script>\nexport default {};\n</script>\n",
    options: PRESET
  }
];
