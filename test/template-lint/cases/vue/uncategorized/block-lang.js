const PRESET = {
  script: {
    lang: "ts"
  }
};

export const CASES = [
  {
    name: "a missing script lang is reported with the preset",
    filename: "Case.vue",
    code: "<script setup>\nconst a = 1;\n</script>\n\n<template>\n  <p>{{ a }}</p>\n</template>\n",
    options: [PRESET]
  },
  {
    name: "a wrong script lang is reported with the preset",
    filename: "Case.vue",
    code: '<script setup lang="tsx">\nconst a = 1;\n</script>\n',
    options: [PRESET]
  },
  {
    name: "ts passes with the preset",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nconst a = 1;\n</script>\n\n<style lang="scss">\np { color: red; }\n</style>\n',
    options: [PRESET]
  },
  {
    name: "the defaults report any explicit lang",
    filename: "Case.vue",
    code: '<script lang="js">\n</script>\n\n<template lang="pug">\np x\n</template>\n\n<style lang="scss">\n</style>\n'
  },
  {
    name: "allowNoLang with several languages reports the phrase",
    filename: "Case.vue",
    code: '<script lang="coffee">\n</script>\n',
    options: [
      {
        script: {
          lang: ["ts", "tsx", "js"]
        }
      }
    ]
  },
  {
    name: "a required block that is missing is reported",
    filename: "Case.vue",
    code: "<template>\n  <p>x</p>\n</template>\n",
    options: [
      {
        script: {
          lang: "ts",
          required: true
        },
        style: {
          allowNoLang: true
        }
      }
    ]
  }
];
