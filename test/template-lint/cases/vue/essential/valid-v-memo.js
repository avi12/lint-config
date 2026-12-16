export const CASES = [
  {
    name: "argument, modifiers, missing value and inside v-for are reported",
    filename: "Case.vue",
    code: `<template>
  <div v-memo:a="[x]" />
  <div v-memo.a.b="[x]" />
  <div v-memo />
  <div v-for="item in list"><span v-memo="[item]" /></div>
</template>
`
  },
  {
    name: "non-array values are reported",
    filename: "Case.vue",
    code: `<template>
  <div v-memo="{ x }" />
  <div v-memo="() => [x]" />
  <div v-memo="cond ? [x] : 1" />
  <div v-memo="(a, 'b')" />
  <div v-memo="a = 1" />
</template>
`
  },
  {
    name: "arrays and v-memo on the v-for element are allowed",
    filename: "Case.vue",
    code: `<template>
  <div v-memo="[x, y]" />
  <div v-for="item in list" v-memo="[item]" :key="item" />
  <div v-memo="list" />
</template>
`
  }
];
