export const CASES = [
  {
    name: "duplicate attributes are reported",
    filename: "Case.vue",
    code: `<template>
  <MyComponent :foo="a" foo="b" />
  <div class="a" class="b" :style="x" :style="y" />
</template>
`
  },
  {
    name: "class and style coexistence can be disallowed",
    filename: "Case.vue",
    code: `<template>
  <div class="a" :class="b" style="c" :style="d" />
</template>
`,
    options: [
      {
        allowCoexistClass: false,
        allowCoexistStyle: false
      }
    ]
  },
  {
    name: "a static and bound class or style coexist by default",
    filename: "Case.vue",
    code: `<template>
  <div class="a" :class="b" style="c" :style="d" v-on:click="e" @click="f" />
</template>
`
  }
];
