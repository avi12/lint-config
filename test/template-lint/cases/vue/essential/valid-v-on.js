export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<template>\n  <div @click="foo" @keyup.enter.ctrl="bar" @submit.prevent></div>\n</template>\n'
  },
  {
    name: "bad modifier",
    filename: "Case.vue",
    code: '<template>\n  <div @click.aaa="foo"></div>\n</template>\n'
  },
  {
    name: "keyword",
    filename: "Case.vue",
    code: '<template>\n  <div @click="delete"></div>\n</template>\n'
  },
  {
    name: "no value",
    filename: "Case.vue",
    code: "<template>\n  <div @click></div>\n</template>\n"
  },
  {
    name: "custom modifier",
    filename: "Case.vue",
    code: '<template>\n  <div @click.bbb="foo"></div>\n</template>\n',
    options: [{ modifiers: ["bbb"] }]
  }
];
