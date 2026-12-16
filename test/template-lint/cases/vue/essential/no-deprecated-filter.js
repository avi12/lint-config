export const CASES = [
  {
    name: "a filter in text is reported",
    filename: "Case.vue",
    code: "<template>\n  <p>{{ price | currency }}</p>\n</template>\n"
  },
  {
    name: "a filter in a binding is reported",
    filename: "Case.vue",
    code: '<template>\n  <p :title="name | upper | trim">x</p>\n</template>\n'
  },
  {
    name: "a bitwise or in parentheses is allowed",
    filename: "Case.vue",
    code: "<template>\n  <p>{{ (a | b) }}</p>\n</template>\n"
  }
];
