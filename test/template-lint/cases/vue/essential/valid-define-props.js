export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<script setup lang="ts">\ndefineProps<{ a: string }>();\n</script>\n'
  },
  {
    name: "type and arg",
    filename: "Case.vue",
    code: '<script setup lang="ts">\ndefineProps<{ a: string }>({ a: String });\n</script>\n'
  },
  {
    name: "local ref",
    filename: "Case.vue",
    code: "<script setup>\nconst def = { a: String };\ndefineProps(def);\n</script>\n"
  },
  {
    name: "multiple",
    filename: "Case.vue",
    code: "<script setup>\ndefineProps({ a: String });\ndefineProps({ b: String });\n</script>\n"
  },
  {
    name: "not defined",
    filename: "Case.vue",
    code: "<script setup>\ndefineProps();\n</script>\n"
  },
  {
    name: "defined in both",
    filename: "Case.vue",
    code: "<script>\nexport default { props: { a: String } };\n</script>\n<script setup>\ndefineProps({ b: String });\n</script>\n"
  },
  {
    name: "empty with export",
    filename: "Case.vue",
    code: "<script>\nexport default { props: { a: String } };\n</script>\n<script setup>\ndefineProps();\n</script>\n"
  },
  {
    name: "withDefaults",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nconst props = withDefaults(defineProps<{ a?: string }>({ a: String }), { a: "x" });\n</script>\n'
  }
];
