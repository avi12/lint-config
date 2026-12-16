export const CASES = [
  {
    name: "empty elements must self-close with defaults",
    filename: "Case.vue",
    code: "<template>\n  <div>\n    <span></span>\n    <img>\n    <MyComp></MyComp>\n    <svg><path></path></svg>\n    <math><mi></mi></math>\n  </div>\n</template>\n"
  },
  {
    name: "void self-closing is disallowed by default",
    filename: "Case.vue",
    code: "<template>\n  <div>\n    <img/>\n  </div>\n</template>\n"
  },
  {
    name: "preset options",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <span></span>\n    <img>\n    <br/>\n    <MyComp></MyComp>\n    <template v-if="a"></template>\n  </div>\n</template>\n',
    options: [
      {
        html: {
          void: "always",
          normal: "always",
          component: "always"
        }
      }
    ]
  },
  {
    name: "never disallows self-closing",
    filename: "Case.vue",
    code: "<template>\n  <div>\n    <span />\n    <MyComp/>\n    <svg><path /></svg>\n  </div>\n</template>\n",
    options: [
      {
        html: {
          normal: "never",
          component: "never"
        },
        svg: "never"
      }
    ]
  },
  {
    name: "non-empty elements pass",
    filename: "Case.vue",
    code: "<template>\n  <div><span>x</span></div>\n</template>\n"
  }
];
