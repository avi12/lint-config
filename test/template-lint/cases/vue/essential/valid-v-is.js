export const CASES = [
  {
    name: "argument, modifiers, missing value and component owner are reported",
    filename: "Case.vue",
    code: `<template>
  <div v-is:a="foo" />
  <div v-is.a.b="foo" />
  <div v-is />
  <div v-is="" />
  <MyComponent v-is="foo" />
</template>
`
  },
  {
    name: "v-is on a native element is allowed",
    filename: "Case.vue",
    code: `<template>
  <tr v-is="'my-row'" />
</template>
`
  }
];
