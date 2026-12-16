export const CASES = [
  {
    name: "longform is reported with shorthand",
    filename: "Case.vue",
    code: '<template>\n  <div v-bind:foo="bar" v-bind:a.prop="b" />\n</template>\n',
    options: ["shorthand"]
  },
  {
    name: "shorthand is reported with longform",
    filename: "Case.vue",
    code: '<template>\n  <div :foo="bar" .baz="qux" />\n</template>\n',
    options: ["longform"]
  },
  {
    name: "same-name always",
    filename: "Case.vue",
    code: '<template>\n  <div :foo="foo" :my-name="myName" :other="x" />\n</template>\n',
    options: [
      "shorthand",
      {
        sameNameShorthand: "always"
      }
    ]
  },
  {
    name: "same-name never",
    filename: "Case.vue",
    code: "<template>\n  <div :foo :bar-baz />\n</template>\n",
    options: [
      "shorthand",
      {
        sameNameShorthand: "never"
      }
    ]
  }
];
