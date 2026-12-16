export const CASES = [
  {
    name: "a key on a plain template is reported",
    filename: "Case.vue",
    code: '\n<template>\n  <div>\n    <template key="a"><p>x</p></template>\n    <template :key="b"><p>y</p></template>\n  </div>\n</template>\n'
  },
  {
    name: "a key on a v-for template is allowed",
    filename: "Case.vue",
    code: '\n<template>\n  <div>\n    <template v-for="item in items" :key="item"><p>x</p></template>\n  </div>\n</template>\n'
  }
];
