export const CASES = [
  {
    name: "camelCase events are reported without autofix",
    filename: "Case.vue",
    code: '<template>\n  <MyComp @customEvent="h" v-on:otherEvent="h" />\n</template>\n',
    options: ["always"]
  },
  {
    name: "autofix converts",
    filename: "Case.vue",
    code: '<template>\n  <MyComp @customEvent="h" @my_event="h" />\n</template>\n',
    options: [
      "always",
      {
        autofix: true
      }
    ]
  },
  {
    name: "never with autofix",
    filename: "Case.vue",
    code: '<template>\n  <MyComp @custom-event="h" />\n</template>\n',
    options: [
      "never",
      {
        autofix: true
      }
    ]
  },
  {
    name: "native elements and ignores pass",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <div @customEvent="h" />\n    <MyComp @custom-event="h" />\n    <MyComp @fooBar="h" />\n    <IgnoredComp @fooBar="h" />\n  </div>\n</template>\n',
    options: [
      "always",
      {
        ignore: ["foo"],
        ignoreTags: ["IgnoredComp"]
      }
    ]
  }
];
