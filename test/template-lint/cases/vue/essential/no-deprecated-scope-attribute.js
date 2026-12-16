export const CASES = [
  {
    name: "scope is reported and fixed to slot-scope",
    filename: "Case.vue",
    code: `<template>
  <ListComponent>
    <template scope="props">{{ props.title }}</template>
  </ListComponent>
</template>
`
  },
  {
    name: "slot-scope and v-slot are allowed",
    filename: "Case.vue",
    code: `<template>
  <ListComponent>
    <template slot-scope="props">{{ props.title }}</template>
    <template v-slot:item="props">{{ props.title }}</template>
  </ListComponent>
</template>
`
  }
];
