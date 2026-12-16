export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<template>\n  <div v-html="foo"></div>\n</template>\n'
  },
  {
    name: "argument modifier",
    filename: "Case.vue",
    code: '<template>\n  <div v-html:aaa.bbb="foo"></div>\n</template>\n'
  },
  {
    name: "missing value",
    filename: "Case.vue",
    code: "<template>\n  <div v-html></div>\n</template>\n"
  },
  {
    name: "empty value",
    filename: "Case.vue",
    code: '<template>\n  <div v-html=""></div>\n</template>\n'
  }
];
