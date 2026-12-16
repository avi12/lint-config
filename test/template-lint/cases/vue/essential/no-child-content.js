export const CASES = [
  {
    name: "child content under v-html and v-text is reported",
    filename: "Case.vue",
    code: `<template>
  <div v-html="html">child</div>
  <div v-text="text">
    <span>child</span>
    <!-- note -->
  </div>
</template>
`
  },
  {
    name: "additionalDirectives are checked",
    filename: "Case.vue",
    code: `<template>
  <div v-t="key">child</div>
</template>
`,
    options: [{ additionalDirectives: ["t"] }]
  },
  {
    name: "empty or whitespace children are allowed",
    filename: "Case.vue",
    code: `<template>
  <div v-html="html"></div>
  <div v-text="text">
  </div>
  <img v-html="x" />
  <div v-show="x">child</div>
</template>
`
  }
];
