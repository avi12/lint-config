export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<template>\n  <div v-bind:foo.prop="bar" :baz.camel="qux"></div>\n</template>\n'
  },
  {
    name: "bad modifier",
    filename: "Case.vue",
    code: '<template>\n  <div :foo.unknown="bar"></div>\n</template>\n'
  },
  {
    name: "missing value",
    filename: "Case.vue",
    code: "<template>\n  <div v-bind:foo></div>\n</template>\n"
  },
  {
    name: "empty value",
    filename: "Case.vue",
    code: '<template>\n  <div :foo=""></div>\n</template>\n'
  }
];
