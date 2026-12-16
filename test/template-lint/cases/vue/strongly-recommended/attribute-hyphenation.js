export const CASES = [
  {
    name: "camelCase attributes on components are reported",
    filename: "Case.vue",
    code: '<template>\n  <MyComp myProp="a" :otherProp="b" v-model:modelThing="c" data-fooBar="d" />\n</template>\n'
  },
  {
    name: "hyphenated and native attributes pass",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <MyComp my-prop="a" />\n    <div myProp="b" />\n    <svg viewBox="0 0 1 1" />\n  </div>\n</template>\n'
  },
  {
    name: "unfixable names are reported without a fix",
    filename: "Case.vue",
    code: '<template>\n  <MyComp my_prop="a" :fooBar.sync="b" :MyProp="c" />\n</template>\n'
  },
  {
    name: "never reports hyphens",
    filename: "Case.vue",
    code: '<template>\n  <MyComp my-prop="a" myOther="b" />\n</template>\n',
    options: ["never"]
  },
  {
    name: "ignore and ignoreTags apply",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <MyComp fooBar="a" />\n    <OtherComp barBaz="b" />\n    <slot someProp="c" />\n  </div>\n</template>\n',
    options: [
      "always",
      {
        ignore: ["fooBar"],
        ignoreTags: ["/^Other/"]
      }
    ]
  }
];
