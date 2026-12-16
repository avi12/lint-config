export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<template>\n  <div foo="a" :bar="b"></div>\n</template>\n'
  },
  {
    name: "invalid static",
    filename: "Case.vue",
    code: '<template>\n  <div 0abc="a"></div>\n</template>\n'
  },
  {
    name: "invalid bind",
    filename: "Case.vue",
    code: '<template>\n  <div :0abc="b"></div>\n</template>\n'
  },
  {
    name: "component ignored",
    filename: "Case.vue",
    code: '<template>\n  <MyComp 0abc="a"></MyComp>\n</template>\n'
  }
];
