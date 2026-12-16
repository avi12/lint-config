export const CASES = [
  {
    name: "an element without a toggle inside transition is reported",
    filename: "Case.vue",
    code: `<template>
  <transition><div class="a" /></transition>
  <transition :appear="false"><p /></transition>
</template>
`
  },
  {
    name: "additionalDirectives extend the list",
    filename: "Case.vue",
    code: `<template>
  <transition><div /></transition>
  <transition><div v-custom /></transition>
</template>
`,
    options: [{ additionalDirectives: ["custom", "other"] }]
  },
  {
    name: "toggled elements, components, slots and appear are allowed",
    filename: "Case.vue",
    code: `<template>
  <transition><div v-if="a" /></transition>
  <transition><div v-show="a" /></transition>
  <transition><div :key="k" /></transition>
  <transition><MyComponent /></transition>
  <transition><slot /></transition>
  <transition appear><div /></transition>
</template>
`
  }
];
