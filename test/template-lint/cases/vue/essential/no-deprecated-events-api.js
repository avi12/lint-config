export const CASES = [
  {
    name: "$on, $off and $once on this are reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  mounted() {\n    this.$on("a", f);\n    this.$off("a", f);\n    this?.$once("a", f);\n    this["$on"]("b", f);\n  }\n};\n</script>\n'
  },
  {
    name: "$emit, optional calls and other objects are allowed",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  mounted() {\n    this.$emit("a");\n    this.$on?.("a", f);\n    bus.$on("a", f);\n  }\n};\n</script>\n'
  }
];
