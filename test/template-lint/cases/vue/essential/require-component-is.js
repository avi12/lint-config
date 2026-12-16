export const CASES = [
  {
    name: "a component without v-bind:is is reported",
    filename: "Case.vue",
    code: '\n<template>\n  <div>\n    <component></component>\n    <component is="foo"></component>\n  </div>\n</template>\n'
  },
  {
    name: "bound is passes",
    filename: "Case.vue",
    code: '\n<template>\n  <div>\n    <component :is="view"></component>\n    <component v-bind:is="view"></component>\n  </div>\n</template>\n'
  }
];
