export const CASES = [
  {
    name: "v-for shadowing data is reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  data() {\n    return { item: 1 };\n  },\n  methods: {\n    idx() {}\n  }\n};\n</script>\n\n<template>\n  <ul>\n    <li v-for="(item, idx) in list" :key="item">\n      <span v-for="item in item.children">{{ item }}</span>\n    </li>\n  </ul>\n</template>\n'
  },
  {
    name: "script setup bindings are reported",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nimport { ref } from "vue";\nconst row = ref(1);\nconst props = defineProps<{ cell: string }>();\n</script>\n\n<template>\n  <ul>\n    <li v-for="row in rows" :key="row">\n      <span v-for="cell in row">{{ cell }}</span>\n    </li>\n  </ul>\n</template>\n'
  },
  {
    name: "allow lets a name through",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  data() {\n    return { item: 1 };\n  }\n};\n</script>\n\n<template>\n  <ul>\n    <li v-for="item in list" :key="item">{{ item }}</li>\n  </ul>\n</template>\n',
    options: [
      {
        allow: ["item"]
      }
    ]
  },
  {
    name: "unique names pass",
    filename: "Case.vue",
    code: '<template>\n  <ul>\n    <li v-for="item in list" :key="item">{{ item }}</li>\n  </ul>\n</template>\n'
  }
];
