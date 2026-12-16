export const CASES = [
  {
    name: "tag and bound tag on RouterLink and router-link are reported",
    filename: "Case.vue",
    code: `<template>
  <RouterLink to="/" tag="li">Home</RouterLink>
  <router-link to="/" :tag="tagName">Home</router-link>
</template>
`
  },
  {
    name: "a custom component list is checked",
    filename: "Case.vue",
    code: `<template>
  <NuxtLink to="/" tag="li">Home</NuxtLink>
  <RouterLink to="/" tag="li">Home</RouterLink>
</template>
`,
    options: [{ components: ["NuxtLink"] }]
  },
  {
    name: "RouterLink without tag is allowed",
    filename: "Case.vue",
    code: `<template>
  <RouterLink to="/">Home</RouterLink>
  <div tag="x"></div>
</template>
`
  }
];
