export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-if="foo"></div><div v-else-if="bar"></div></div>\n</template>\n'
  },
  {
    name: "missing if",
    filename: "Case.vue",
    code: '<template>\n  <div><div></div><div v-else-if="foo"></div></div>\n</template>\n'
  },
  {
    name: "with if",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-if="a"></div><div v-if="b" v-else-if="c"></div></div>\n</template>\n'
  },
  {
    name: "with else",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-if="a"></div><div v-else v-else-if="c"></div></div>\n</template>\n'
  },
  {
    name: "argument modifier missing",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-if="a"></div><div v-else-if:aaa.bbb></div></div>\n</template>\n'
  }
];
