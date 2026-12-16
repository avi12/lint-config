export const CASES = [
  {
    name: "duplicate and covered conditions are reported",
    filename: "Case.vue",
    code: `<template>
  <div v-if="isA" />
  <div v-else-if="isB" />
  <div v-else-if="isA" />
  <div v-if="a || b" />
  <div v-else-if="a" />
  <div v-if="a" />
  <div v-else-if="b && a" />
  <div v-else-if="a && b" />
</template>
`
  },
  {
    name: "distinct conditions and broken chains are allowed",
    filename: "Case.vue",
    code: `<template>
  <div v-if="a" />
  <div v-else-if="b" />
  <div v-else />
  <div v-if="a && b" />
  <div v-else-if="a" />
  <p />
  <div v-if="c" />
</template>
`
  }
];
