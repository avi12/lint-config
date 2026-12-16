export const CASES = [
  {
    name: "longform slots are reported",
    filename: "Case.vue",
    code: '<template>\n  <MyComp>\n    <template v-slot:foo="x">a</template>\n    <template v-slot>b</template>\n    <template v-slot:default>c</template>\n  </MyComp>\n</template>\n',
    options: ["shorthand"]
  },
  {
    name: "default at component",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <MyComp #default="x">a</MyComp>\n    <MyComp v-slot:default>b</MyComp>\n    <MyComp v-slot="y">c</MyComp>\n  </div>\n</template>\n'
  },
  {
    name: "longform option",
    filename: "Case.vue",
    code: "<template>\n  <MyComp>\n    <template #foo>a</template>\n  </MyComp>\n</template>\n",
    options: ["longform"]
  },
  {
    name: "object option",
    filename: "Case.vue",
    code: "<template>\n  <div>\n    <MyComp #default>a</MyComp>\n    <MyComp><template v-slot>b</template><template v-slot:named>c</template></MyComp>\n  </div>\n</template>\n",
    options: [
      {
        atComponent: "shorthand",
        default: "v-slot",
        named: "longform"
      }
    ]
  }
];
