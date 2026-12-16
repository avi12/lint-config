export const CASES = [
  {
    name: "directives in the template produce no findings",
    filename: "Case.vue",
    code: "<!-- eslint-disable -->\n<template>\n  <!-- eslint-disable vue/no-deprecated-filter -->\n  <p>{{ a | b }}</p>\n  <!-- eslint-enable -->\n  <!-- eslint-disable-next-line -->\n  <p>x</p>\n  <p>y</p><!-- eslint-disable-line vue/x, vue/y -- reason -->\n</template>\n"
  },
  {
    name: "reportUnusedDisableDirectives reports unused directives",
    filename: "Case.vue",
    code: "<template>\n  <!-- eslint-disable -->\n  <p>x</p>\n  <!-- eslint-enable -->\n  <!-- eslint-disable vue/a vue/b -->\n  <!-- eslint-disable-next-line vue/c -->\n  <p>y</p>\n</template>\n",
    options: [{ reportUnusedDisableDirectives: true }]
  },
  {
    name: "a file without directives produces no findings",
    filename: "Case.vue",
    code: "<template>\n  <p>x</p>\n</template>\n"
  }
];
