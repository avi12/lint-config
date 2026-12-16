export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<template>\n  <input v-model="foo">\n</template>\n'
  },
  {
    name: "invalid element",
    filename: "Case.vue",
    code: '<template>\n  <div v-model="foo"></div>\n</template>\n'
  },
  {
    name: "file input",
    filename: "Case.vue",
    code: '<template>\n  <input type="file" v-model="foo">\n</template>\n'
  },
  {
    name: "argument and modifier",
    filename: "Case.vue",
    code: '<template>\n  <input v-model:aaa.bbb="foo">\n</template>\n'
  },
  {
    name: "missing value",
    filename: "Case.vue",
    code: "<template>\n  <input v-model>\n</template>\n"
  },
  {
    name: "optional chaining",
    filename: "Case.vue",
    code: '<template>\n  <input v-model="a?.b">\n</template>\n'
  },
  {
    name: "non lhs",
    filename: "Case.vue",
    code: '<template>\n  <input v-model="a + b">\n</template>\n'
  },
  {
    name: "null object",
    filename: "Case.vue",
    code: '<template>\n  <input v-model="(a?.b).c">\n</template>\n'
  },
  {
    name: "iteration variable",
    filename: "Case.vue",
    code: '<template>\n  <div><input v-for="x in list" v-model="x"></div>\n</template>\n'
  },
  {
    name: "component argument",
    filename: "Case.vue",
    code: '<template>\n  <MyComp v-model:value.custom="foo" />\n</template>\n'
  }
];
