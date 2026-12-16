export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-if="foo"></div><div v-else></div></div>\n</template>\n'
  },
  {
    name: "missing if",
    filename: "Case.vue",
    code: "<template>\n  <div><div></div><div v-else></div></div>\n</template>\n"
  },
  {
    name: "with if",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-if="a"></div><div v-if="b" v-else></div></div>\n</template>\n'
  },
  {
    name: "with else-if",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-if="a"></div><div v-else-if="b" v-else></div></div>\n</template>\n'
  },
  {
    name: "argument modifier value",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-if="a"></div><div v-else:aaa.bbb="c"></div></div>\n</template>\n'
  }
];
