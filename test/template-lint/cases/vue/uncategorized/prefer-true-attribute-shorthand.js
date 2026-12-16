export const CASES = [
  {
    name: "a true binding on a component is reported",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <MyComp :show="true" v-bind:open="true" />\n    <input :disabled="true" />\n    <MyComp show />\n  </div>\n</template>\n'
  },
  {
    name: "never reports the shorthand",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <MyComp show :open="true" />\n  </div>\n</template>\n',
    options: ["never"]
  },
  {
    name: "except inverts the check",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <MyComp show value :open="true" />\n  </div>\n</template>\n',
    options: ["always", { except: ["value", "/^op/"] }]
  }
];
