export const CASES = [
  {
    name: "v-html is reported",
    filename: "Case.vue",
    code: '<template>\n  <div v-html="raw" />\n</template>\n'
  },
  {
    name: "other directives pass",
    filename: "Case.vue",
    code: '<template>\n  <div v-text="raw" />\n</template>\n'
  },
  {
    name: "ignorePattern skips matching identifiers and expressions",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <p v-html="safeHtml" />\n    <p v-html="getSafe(x)" />\n    <p v-html="danger" />\n  </div>\n</template>\n',
    options: [
      {
        ignorePattern: "^(safe|getSafe)"
      }
    ]
  }
];
