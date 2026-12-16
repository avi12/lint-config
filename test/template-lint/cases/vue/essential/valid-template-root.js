export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: "<template>\n  <div>x</div>\n</template>\n"
  },
  {
    name: "no child",
    filename: "Case.vue",
    code: "<template>\n  \n</template>\n"
  },
  {
    name: "src with children",
    filename: "Case.vue",
    code: '<template src="./a.html">\n  <div>x</div>\n</template>\n'
  },
  {
    name: "src empty",
    filename: "Case.vue",
    code: '<template src="./a.html"></template>\n'
  }
];
