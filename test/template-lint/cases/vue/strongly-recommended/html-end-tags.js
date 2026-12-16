export const CASES = [
  {
    name: "missing end tags are reported and fixed",
    filename: "Case.vue",
    code: "<template>\n  <div>\n    <p>text\n  </div>\n</template>\n"
  },
  {
    name: "void and self-closing elements pass",
    filename: "Case.vue",
    code: "<template>\n  <div>\n    <img>\n    <span />\n  </div>\n</template>\n"
  }
];
