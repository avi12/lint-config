export const CASES = [
  {
    name: "an unused ref is reported",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <input ref="used" />\n    <input ref="unused" />\n    <p @click="$refs.used.focus()">x</p>\n  </div>\n</template>\n'
  },
  {
    name: "refs read in options script count as used",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  mounted() {\n    const { a } = this.$refs;\n    this.$refs.b.focus();\n  }\n};\n</script>\n\n<template>\n  <div>\n    <p ref="a" />\n    <p ref="b" />\n    <p ref="c" />\n  </div>\n</template>\n'
  },
  {
    name: "script setup bindings and useTemplateRef count as used",
    filename: "Case.vue",
    code: '<script setup>\nimport { ref, useTemplateRef } from "vue";\nconst box = ref();\nconst other = useTemplateRef("field");\n</script>\n\n<template>\n  <div>\n    <p ref="box" />\n    <p ref="field" />\n    <p ref="stray" />\n  </div>\n</template>\n'
  },
  {
    name: "an unknown $refs access disables the rule",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <p ref="a" />\n    <p @click="use($refs)">x</p>\n  </div>\n</template>\n'
  },
  {
    name: "setup return values count as used",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  setup() {\n    return { a: 1 };\n  }\n};\n</script>\n\n<template>\n  <p ref="a" />\n</template>\n'
  }
];
