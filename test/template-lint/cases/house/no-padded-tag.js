export const CASES = [
  {
    name: "blank lines after an opening and before a closing tag are removed",
    code: '<script lang="ts">\n\n  const value = 1;\n\n</script>\n\n<div>\n\n  <p>{value}</p>\n\n</div>\n'
  },
  {
    name: "tight tags pass",
    code: '<script lang="ts">\n  const value = 1;\n</script>\n\n<div>\n  <p>{value}</p>\n</div>\n'
  },
  {
    name: "a Vue template element is checked too",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nconst value = 1;\n</script>\n\n<template>\n  <div>\n\n    <p>{{ value }}</p>\n  </div>\n</template>\n'
  }
];
