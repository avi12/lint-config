export const CASES = [
  {
    name: "keycode modifiers are reported and fixed when known",
    filename: "Case.vue",
    code: `<template>
  <input @keyup.13="onEnter" @keydown.65="onA" @keyup.999="onOther" />
</template>
`
  },
  {
    name: "digit modifiers and named keys are allowed",
    filename: "Case.vue",
    code: `<template>
  <input @keyup.0="onZero" @keyup.enter="onEnter" />
</template>
`
  }
];
