export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<script setup lang="ts">\ndefineEmits<{ (e: "a"): void }>();\n</script>\n'
  },
  {
    name: "type and arg",
    filename: "Case.vue",
    code: '<script setup lang="ts">\ndefineEmits<{ (e: "a"): void }>(["a"]);\n</script>\n'
  },
  {
    name: "local ref",
    filename: "Case.vue",
    code: '<script setup>\nconst def = ["a"];\ndefineEmits(def);\n</script>\n'
  },
  {
    name: "multiple",
    filename: "Case.vue",
    code: '<script setup>\ndefineEmits(["a"]);\ndefineEmits(["b"]);\n</script>\n'
  },
  {
    name: "not defined",
    filename: "Case.vue",
    code: "<script setup>\nconst emit = defineEmits();\n</script>\n"
  },
  {
    name: "defined in both",
    filename: "Case.vue",
    code: '<script>\nexport default { emits: ["a"] };\n</script>\n<script setup>\ndefineEmits(["b"]);\n</script>\n'
  }
];
