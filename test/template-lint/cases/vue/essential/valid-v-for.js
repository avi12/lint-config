export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<template>\n  <div><MyComp v-for="item in list" :key="item.id"></MyComp></div>\n</template>\n'
  },
  {
    name: "require key",
    filename: "Case.vue",
    code: '<template>\n  <div><MyComp v-for="item in list"></MyComp></div>\n</template>\n'
  },
  {
    name: "key not using var",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-for="item in list" :key="foo"></div></div>\n</template>\n'
  },
  {
    name: "template child key",
    filename: "Case.vue",
    code: '<template>\n  <div><template v-for="x in list"><MyComp></MyComp></template></div>\n</template>\n'
  },
  {
    name: "argument modifier",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-for:aaa.bbb="x in list"></div></div>\n</template>\n'
  },
  {
    name: "missing value",
    filename: "Case.vue",
    code: "<template>\n  <div><div v-for></div></div>\n</template>\n"
  },
  {
    name: "unexpected expression",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-for="foo"></div></div>\n</template>\n'
  },
  {
    name: "empty alias",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-for="(,a,b) in list"></div></div>\n</template>\n'
  },
  {
    name: "invalid alias",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-for="(a,{b},[c]) in list"></div></div>\n</template>\n'
  },
  {
    name: "empty key alias",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-for="(a,,c) in list"></div></div>\n</template>\n'
  },
  {
    name: "allowEmptyAlias",
    filename: "Case.vue",
    code: '<template>\n  <div><div v-for="(,a,b) in list"></div></div>\n</template>\n',
    options: [{ allowEmptyAlias: true }]
  }
];
