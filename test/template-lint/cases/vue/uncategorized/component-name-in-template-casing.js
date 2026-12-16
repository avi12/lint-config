export const CASES = [
  {
    name: "kebab-case registered components are reported and fixed",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nimport MyButton from "./MyButton.vue";\nimport type TypeOnly from "./TypeOnly.vue";\nimport * as Forms from "./forms";\n</script>\n\n<template>\n  <div>\n    <my-button>x</my-button>\n    <my-button />\n    <forms.text-input />\n    <type-only />\n    <unregistered-thing />\n    <MyButton />\n  </div>\n</template>\n',
    options: ["PascalCase"]
  },
  {
    name: "components option registration counts",
    filename: "Case.vue",
    code: '<script>\nimport FooBar from "./FooBar.vue";\nexport default {\n  components: { FooBar }\n};\n</script>\n\n<template>\n  <foo-bar><component is="x" /><transition /></foo-bar>\n</template>\n',
    options: ["PascalCase"]
  },
  {
    name: "kebab-case with every component checked",
    filename: "Case.vue",
    code: "<template>\n  <div>\n    <FooBar />\n    <foo-bar />\n    <Ignored />\n  </div>\n</template>\n",
    options: [
      "kebab-case",
      {
        registeredComponentsOnly: false,
        ignores: ["/^Ign/"]
      }
    ]
  },
  {
    name: "globals register names and patterns",
    filename: "Case.vue",
    code: "<template>\n  <div>\n    <router-link />\n    <el-button />\n    <other-thing />\n  </div>\n</template>\n",
    options: ["PascalCase", { globals: ["RouterLink", "/^el-/"] }]
  }
];
