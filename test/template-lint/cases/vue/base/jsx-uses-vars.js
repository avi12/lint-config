export const CASES = [
  {
    name: "a component without JSX produces no findings",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nimport Foo from "./Foo.vue";\nconst a = 1;\n</script>\n\n<template>\n  <Foo :a="a" />\n</template>\n'
  }
];
