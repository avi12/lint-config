export const CASES = [
  {
    name: "sync is reported and fixed to v-model",
    filename: "Case.vue",
    code: `<template>
  <MyComponent v-bind:propName.sync="foo" />
  <MyComponent :propName.sync="foo" />
</template>
`
  },
  {
    name: "sync with other modifiers or a dynamic argument is reported only",
    filename: "Case.vue",
    code: `<template>
  <MyComponent :propName.sync.camel="foo" />
  <MyComponent v-bind.sync="foo" />
</template>
`
  },
  {
    name: "v-model and plain binds are allowed",
    filename: "Case.vue",
    code: `<template>
  <MyComponent v-model:propName="foo" :other="bar" />
</template>
`
  }
];
