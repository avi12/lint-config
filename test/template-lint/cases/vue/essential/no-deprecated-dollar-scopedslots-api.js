export const CASES = [
  {
    name: "$scopedSlots is reported and fixed to $slots",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  render() {\n    return this.$scopedSlots.default();\n  }\n};\n</script>\n\n<template>\n  <div v-if="$scopedSlots.header">x</div>\n</template>\n'
  },
  {
    name: "$slots is allowed",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  render() {\n    return this.$slots.default();\n  }\n};\n</script>\n\n<template>\n  <div v-if="$slots.header">x</div>\n</template>\n'
  }
];
