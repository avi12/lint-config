export const CASES = [
  {
    name: "string literal bindings are reported and fixed",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <p :id="\'foo\'" v-bind:title="`bar`" :alt=\'"q"\' />\n    <p :data-a="\'a\\"b\'" />\n  </div>\n</template>\n'
  },
  {
    name: "comments and escapes are reported without a fix",
    filename: "Case.vue",
    code: "<template>\n  <div>\n    <p :id=\"'foo' /* c */\" :title=\"'a\\nb'\" />\n  </div>\n</template>\n"
  },
  {
    name: "ignore options skip comments and escapes",
    filename: "Case.vue",
    code: "<template>\n  <div>\n    <p :id=\"'foo' /* c */\" :title=\"'a\\nb'\" />\n  </div>\n</template>\n",
    options: [
      {
        ignoreIncludesComment: true,
        ignoreStringEscape: true
      }
    ]
  },
  {
    name: "dynamic values and modifiers are allowed",
    filename: "Case.vue",
    code: '<template>\n  <p :id="foo" :title.prop="\'x\'" :alt="`a${b}`" v-bind="\'x\'" />\n</template>\n'
  }
];
