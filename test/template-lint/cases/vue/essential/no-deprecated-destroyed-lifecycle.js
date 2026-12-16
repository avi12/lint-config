export const CASES = [
  {
    name: "destroyed and beforeDestroy are reported and renamed",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  beforeDestroy() {},\n  destroyed: function () {}\n};\n</script>\n"
  },
  {
    name: "shorthand and computed string keys are fixed",
    filename: "Case.vue",
    code: '<script>\nimport { defineComponent } from "vue";\nconst destroyed = () => {};\nexport default defineComponent({\n  destroyed,\n  ["beforeDestroy"]() {}\n});\n</script>\n'
  },
  {
    name: "unmounted is allowed",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  beforeUnmount() {},\n  unmounted() {}\n};\n</script>\n"
  }
];
