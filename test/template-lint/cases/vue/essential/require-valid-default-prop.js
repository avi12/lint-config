export const CASES = [
  {
    name: "mismatched defaults are reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  props: {\n    a: { type: String, default: 1 },\n    b: { type: Array, default: [] },\n    c: { type: Number, default: () => "x" },\n    d: {\n      type: Object,\n      default() {\n        return "y";\n      }\n    },\n    e: { type: [String, Number], default: true },\n    f: { type: Function, default: 1 }\n  }\n};\n</script>\n'
  },
  {
    name: "withDefaults and destructure defaults are checked",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nconst { size = "big" } = withDefaults(defineProps<{ count?: number; size?: number; list?: string[] }>(), {\n  count: "zero",\n  list: []\n});\n</script>\n'
  },
  {
    name: "defineModel defaults are checked",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nconst model = defineModel({ type: String, default: 0 });\nconst typed = defineModel<number>("other", { default: "x" });\n</script>\n'
  },
  {
    name: "valid defaults pass",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  props: {\n    a: { type: String, default: "x" },\n    b: { type: Array, default: () => [] },\n    c: { type: Function, default: () => 1 },\n    d: { type: [Number, String], default: `x` }\n  }\n};\n</script>\n'
  }
];
