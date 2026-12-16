export const CASES = [
  {
    name: "this is reported and fixed by default",
    filename: "Case.vue",
    code: "<template>\n  <div :class=\"this.cls\">{{ this.msg }} {{ this['foo-bar'] }} {{ this.default }}</div>\n</template>\n"
  },
  {
    name: "shadowed and plain names pass",
    filename: "Case.vue",
    code: '<template>\n  <ul>\n    <li v-for="msg in items">{{ this.msg }} {{ msg }}</li>\n  </ul>\n</template>\n'
  },
  {
    name: "always requires this",
    filename: "Case.vue",
    code: '<template>\n  <ul>\n    <li v-for="item in items" :key="item">{{ item }} {{ msg }}</li>\n  </ul>\n</template>\n',
    options: ["always"]
  },
  {
    name: "always is fine with this",
    filename: "Case.vue",
    code: "<template>\n  <div>{{ this.msg }}</div>\n</template>\n",
    options: ["always"]
  }
];
