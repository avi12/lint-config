export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<template>\n  <div v-show="foo"></div>\n</template>\n'
  },
  {
    name: "argument modifier",
    filename: "Case.vue",
    code: '<template>\n  <div v-show:aaa.bbb="foo"></div>\n</template>\n'
  },
  {
    name: "missing value",
    filename: "Case.vue",
    code: "<template>\n  <div v-show></div>\n</template>\n"
  },
  {
    name: "on template",
    filename: "Case.vue",
    code: '<template>\n  <div><template v-show="foo"><p>x</p></template></div>\n</template>\n'
  }
];
