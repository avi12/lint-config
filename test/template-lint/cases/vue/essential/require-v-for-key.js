export const CASES = [
  {
    name: "an element without a key is reported",
    filename: "Case.vue",
    code: '\n<template>\n  <ul>\n    <li v-for="item in items">{{ item }}</li>\n  </ul>\n</template>\n'
  },
  {
    name: "a template forwards the check to its children",
    filename: "Case.vue",
    code: '\n<template>\n  <ul>\n    <template v-for="item in items">\n      <li>{{ item }}</li>\n      <li :key="item">{{ item }}</li>\n    </template>\n  </ul>\n</template>\n'
  },
  {
    name: "keyed elements and custom components pass",
    filename: "Case.vue",
    code: '\n<template>\n  <ul>\n    <li v-for="item in items" :key="item">{{ item }}</li>\n    <MyItem v-for="item in items" />\n  </ul>\n</template>\n'
  }
];
