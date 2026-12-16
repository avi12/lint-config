export const CASES = [
  {
    name: "v-text and v-html on components are reported",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <MyComponent v-text="content" />\n    <my-component v-html="content" />\n    <div is="x" v-html="content" />\n  </div>\n</template>\n'
  },
  {
    name: "HTML elements and allowed components pass",
    filename: "Case.vue",
    code: '<template>\n  <div v-text="content">\n    <p v-html="content" />\n    <RouterLink v-text="content" />\n    <svg><text v-text="content" /></svg>\n  </div>\n</template>\n',
    options: [{ allow: ["router-link"] }]
  }
];
