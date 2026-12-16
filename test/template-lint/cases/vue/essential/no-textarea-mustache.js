export const CASES = [
  {
    name: "a mustache in a textarea is reported",
    filename: "Case.vue",
    code: "\n<template>\n  <textarea>{{ message }}</textarea>\n</template>\n"
  },
  {
    name: "v-model and attribute bindings pass",
    filename: "Case.vue",
    code: '\n<template>\n  <textarea v-model="message" :rows="rows"></textarea>\n</template>\n'
  }
];
