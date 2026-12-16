export const CASES = [
  {
    name: "in is reported and fixed to of",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <p v-for="x in xs">{{ x }}</p>\n    <p v-for="(x, i) in xs">{{ i }}</p>\n    <p v-for="x of xs">{{ x }}</p>\n  </div>\n</template>\n',
    options: ["of"]
  },
  {
    name: "the default prefers in",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <p v-for="x of xs">{{ x }}</p>\n    <p v-for="x in xs">{{ x }}</p>\n  </div>\n</template>\n'
  }
];
