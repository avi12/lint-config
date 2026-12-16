export const CASES = [
  {
    name: "a key using the iteration variable on a child is reported",
    filename: "Case.vue",
    code: `<template>
  <template v-for="item in list">
    <div :key="item.id" />
  </template>
</template>
`
  },
  {
    name: "keys on the template, conditional children or unrelated keys are allowed",
    filename: "Case.vue",
    code: `<template>
  <template v-for="item in list" :key="item.id">
    <div :key="item.id" />
  </template>
  <template v-for="item in list">
    <div v-if="item.a" :key="item.id" />
    <div :key="other" />
  </template>
</template>
`
  }
];
