export const CASES = [
  {
    name: "attributes and directives on a fragment template are reported",
    filename: "Case.vue",
    code: '\n<template>\n  <div>\n    <template v-if="ok" class="a" :id="b" v-show="c"><p>x</p></template>\n  </div>\n</template>\n'
  },
  {
    name: "key and fragment directives pass",
    filename: "Case.vue",
    code: '\n<template>\n  <div>\n    <template v-for="item in items" :key="item" v-if="ok"><p>x</p></template>\n    <template class="a"><p>y</p></template>\n  </div>\n</template>\n'
  }
];
