export const CASES = [
  {
    name: "a v-if not using the iteration variable is reported",
    filename: "Case.vue",
    code: '\n<template>\n  <ul>\n    <li v-for="item in items" v-if="shown" :key="item">{{ item }}</li>\n  </ul>\n</template>\n'
  },
  {
    name: "a v-if using the iteration variable of an identifier is reported",
    filename: "Case.vue",
    code: '\n<template>\n  <ul>\n    <li v-for="item in items" v-if="item.ok" :key="item.id">{{ item }}</li>\n  </ul>\n</template>\n'
  },
  {
    name: "a v-if using the iteration variable of an expression is reported",
    filename: "Case.vue",
    code: '\n<template>\n  <ul>\n    <li v-for="item in list.items" v-if="item.ok" :key="item.id">{{ item }}</li>\n  </ul>\n</template>\n'
  },
  {
    name: "allowUsingIterationVar allows the iteration variable",
    filename: "Case.vue",
    code: '\n<template>\n  <ul>\n    <li v-for="item in items" v-if="item.ok" :key="item.id">{{ item }}</li>\n  </ul>\n</template>\n',
    options: [{ allowUsingIterationVar: true }]
  },
  {
    name: "v-if on a wrapper passes",
    filename: "Case.vue",
    code: '\n<template>\n  <ul v-if="shown">\n    <li v-for="item in items" :key="item">{{ item }}</li>\n  </ul>\n</template>\n'
  }
];
