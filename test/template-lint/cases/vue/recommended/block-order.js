export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: "<script setup>\nconst a = 1;\n</script>\n\n<template>\n  <div>x</div>\n</template>\n\n<style>\n.a {}\n</style>\n",
    options: [{ order: ["script", "template", "style"] }]
  },
  {
    name: "style first",
    filename: "Case.vue",
    code: "<style>\n.a {}\n</style>\n\n<template>\n  <div>x</div>\n</template>\n\n<script setup>\nconst a = 1;\n</script>\n",
    options: [{ order: ["script", "template", "style"] }]
  },
  {
    name: "attribute selector",
    filename: "Case.vue",
    code: "<template>\n  <div>x</div>\n</template>\n\n<script setup>\nconst a = 1;\n</script>\n",
    options: [{ order: ["script[setup]", "template"] }]
  },
  {
    name: "bad selector",
    filename: "Case.vue",
    code: "<template>\n  <div>x</div>\n</template>\n",
    options: [{ order: ["template:hover", "script"] }]
  },
  {
    name: "default order",
    filename: "Case.vue",
    code: "<style scoped>\n.a {}\n</style>\n\n<template>\n  <div>x</div>\n</template>\n"
  }
];
