export const CASES = [
  {
    name: "native modifier is reported",
    filename: "Case.vue",
    code: `<template>
  <MyComponent v-on:click.native="onClick" @keyup.enter.native="onKey" />
</template>
`
  },
  {
    name: "native as an argument and other modifiers are allowed",
    filename: "Case.vue",
    code: `<template>
  <MyComponent @native="onClick" @click.stop="onClick" />
</template>
`
  }
];
