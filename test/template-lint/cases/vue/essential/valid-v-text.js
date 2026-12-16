export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<template>\n  <div v-text="foo"></div>\n</template>\n'
  },
  {
    name: "argument modifier",
    filename: "Case.vue",
    code: '<template>\n  <div v-text:aaa.bbb="foo"></div>\n</template>\n'
  },
  {
    name: "missing value",
    filename: "Case.vue",
    code: "<template>\n  <div v-text></div>\n</template>\n"
  }
];
