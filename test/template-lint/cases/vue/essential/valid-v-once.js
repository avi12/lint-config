export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: "<template>\n  <div v-once></div>\n</template>\n"
  },
  {
    name: "argument modifier value",
    filename: "Case.vue",
    code: '<template>\n  <div v-once:aaa.bbb="x"></div>\n</template>\n'
  }
];
