export const CASES = [
  {
    name: "unused v-for variables are reported",
    filename: "Case.vue",
    code: '\n<template>\n  <ol>\n    <li v-for="(item, index) in items" :key="item">x</li>\n    <li v-for="(a, b, c) in items" :key="b">x</li>\n  </ol>\n</template>\n'
  },
  {
    name: "unused slot props are reported",
    filename: "Case.vue",
    code: '\n<template>\n  <MyList>\n    <template #default="{ item, extra }">{{ item }}</template>\n  </MyList>\n</template>\n'
  },
  {
    name: "ignorePattern skips matching names and suggests underscores",
    filename: "Case.vue",
    code: '\n<template>\n  <ol>\n    <li v-for="(_item, index) in items" :key="1">x</li>\n  </ol>\n</template>\n',
    options: [{ ignorePattern: "^_" }]
  },
  {
    name: "a variable used as a component tag passes",
    filename: "Case.vue",
    code: '\n<template>\n  <MyList>\n    <template #default="{ Comp }"><Comp /></template>\n  </MyList>\n</template>\n'
  },
  {
    name: "used variables pass",
    filename: "Case.vue",
    code: '\n<template>\n  <ol>\n    <li v-for="(item, index) in items" :key="index">{{ item }}</li>\n  </ol>\n</template>\n'
  }
];
