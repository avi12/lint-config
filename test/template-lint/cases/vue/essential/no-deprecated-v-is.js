export const CASES = [
  {
    name: "v-is is reported",
    filename: "Case.vue",
    code: `<template>
  <div v-is="'heading'" />
</template>
`
  },
  {
    name: "is is allowed",
    filename: "Case.vue",
    code: `<template>
  <component is="heading" />
</template>
`
  }
];
