export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<template>\n  <div v-if="foo"></div>\n</template>\n'
  },
  {
    name: "with else",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-if="a"></div><div v-if="b" v-else></div></div>\n</template>\n'
  },
  {
    name: "with else-if",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-if="a"></div><div v-if="b" v-else-if="c"></div></div>\n</template>\n'
  },
  {
    name: "argument modifier",
    filename: "Case.vue",
    code: '<template>\n  <div v-if:aaa.bbb="foo"></div>\n</template>\n'
  },
  {
    name: "missing value",
    filename: "Case.vue",
    code: "<template>\n  <div v-if></div>\n</template>\n"
  }
];
