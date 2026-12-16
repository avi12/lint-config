export const CASES = [
  {
    name: "slot on a template is reported and fixed to v-slot",
    filename: "Case.vue",
    code: `<template>
  <LinkList>
    <template slot="name">{{ props.title }}</template>
  </LinkList>
</template>
`
  },
  {
    name: "slot with slot-scope on an element is wrapped in a template",
    filename: "Case.vue",
    code: `<template>
  <LinkList>
    <a slot="name" slot-scope="{ item }">{{ item }}</a>
  </LinkList>
</template>
`
  },
  {
    name: "bound slot is reported and fixed to a dynamic v-slot",
    filename: "Case.vue",
    code: `<template>
  <LinkList>
    <template :slot="name">A</template>
  </LinkList>
</template>
`
  },
  {
    name: "a slot name with symbols and a duplicate slot are not fixed",
    filename: "Case.vue",
    code: `<template>
  <LinkList>
    <template slot="a.b">A</template>
    <template slot="c">C</template>
    <template slot="c">D</template>
  </LinkList>
</template>
`
  },
  {
    name: "ignore and ignoreParents skip matching components",
    filename: "Case.vue",
    code: `<template>
  <LinkList>
    <my-component slot="name">A</my-component>
  </LinkList>
  <other-parent>
    <div slot="x">B</div>
  </other-parent>
</template>
`,
    options: [
      {
        ignore: ["MyComponent"],
        ignoreParents: ["/^other-/"]
      }
    ]
  },
  {
    name: "v-slot is allowed",
    filename: "Case.vue",
    code: `<template>
  <LinkList>
    <template v-slot:name>A</template>
  </LinkList>
</template>
`
  }
];
