const TERNARY_BAN = {
  selector: "VElement > VExpressionContainer ConditionalExpression",
  message: "Do not use a ternary in a template tag - use v-if/v-else instead."
};

export const CASES = [
  {
    name: "a ternary in text is reported",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nconst isOn = true;\n</script>\n\n<template>\n  <p>{{ isOn ? "on" : "off" }}</p>\n</template>\n',
    options: [TERNARY_BAN]
  },
  {
    name: "a ternary in a bound attribute is allowed",
    filename: "Case.vue",
    code: "<script setup lang=\"ts\">\nconst isOn = true;\n</script>\n\n<template>\n  <p :class=\"isOn ? 'on' : 'off'\">x</p>\n</template>\n",
    options: [TERNARY_BAN]
  }
];
