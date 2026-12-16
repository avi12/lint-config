export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<template>\n  <MyComp v-slot="props">{{ props.a }}</MyComp>\n</template>\n'
  },
  {
    name: "owner not custom",
    filename: "Case.vue",
    code: '<template>\n  <div v-slot="x"></div>\n</template>\n'
  },
  {
    name: "named not on template",
    filename: "Case.vue",
    code: '<template>\n  <MyComp v-slot:foo="x"></MyComp>\n</template>\n'
  },
  {
    name: "default with named children",
    filename: "Case.vue",
    code: '<template>\n  <MyComp v-slot="x"><template #foo>a</template></MyComp>\n</template>\n'
  },
  {
    name: "duplicate on element",
    filename: "Case.vue",
    code: '<template>\n  <MyComp v-slot="x" v-slot:foo="y"></MyComp>\n</template>\n'
  },
  {
    name: "duplicate children",
    filename: "Case.vue",
    code: "<template>\n  <MyComp><template #foo>a</template><template #foo>b</template></MyComp>\n</template>\n"
  },
  {
    name: "scope arg",
    filename: "Case.vue",
    code: '<template>\n  <MyComp><template v-slot:[x]="x">a</template></MyComp>\n</template>\n'
  },
  {
    name: "modifier",
    filename: "Case.vue",
    code: "<template>\n  <MyComp><template v-slot:foo.bar>a</template></MyComp>\n</template>\n"
  },
  {
    name: "allowModifiers",
    filename: "Case.vue",
    code: "<template>\n  <MyComp><template v-slot:foo.bar>a</template></MyComp>\n</template>\n",
    options: [{ allowModifiers: true }]
  },
  {
    name: "require value",
    filename: "Case.vue",
    code: "<template>\n  <MyComp v-slot></MyComp>\n</template>\n"
  },
  {
    name: "v-for without var",
    filename: "Case.vue",
    code: '<template>\n  <MyComp><template v-for="i in list" #foo>a</template></MyComp>\n</template>\n'
  },
  {
    name: "v-for with var",
    filename: "Case.vue",
    code: '<template>\n  <MyComp><template v-for="i in list" #[i]>a</template><template v-for="i in list" #[i]>b</template></MyComp>\n</template>\n'
  }
];
