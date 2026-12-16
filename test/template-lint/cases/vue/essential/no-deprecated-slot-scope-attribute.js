export const CASES = [
  {
    name: "slot-scope on a template is fixed to v-slot",
    filename: "Case.vue",
    code: `<template>
  <LinkList>
    <template slot-scope="{ a }">{{ a }}</template>
  </LinkList>
</template>
`
  },
  {
    name: "slot-scope on an element is wrapped in a template",
    filename: "Case.vue",
    code: `<template>
  <LinkList>
    <a slot-scope="{ a }">{{ a }}</a>
  </LinkList>
</template>
`
  },
  {
    name: "slot-scope next to slot is reported but not fixed",
    filename: "Case.vue",
    code: `<template>
  <LinkList>
    <a slot="name" slot-scope="{ a }">{{ a }}</a>
  </LinkList>
</template>
`
  },
  {
    name: "v-slot is allowed",
    filename: "Case.vue",
    code: `<template>
  <LinkList>
    <template v-slot="{ a }">{{ a }}</template>
  </LinkList>
</template>
`
  }
];
