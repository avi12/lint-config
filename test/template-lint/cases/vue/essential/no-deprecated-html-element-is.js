export const CASES = [
  {
    name: "is and :is on HTML elements are reported",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <table is="my-table" />\n    <ul :is="kind" />\n  </div>\n</template>\n'
  },
  {
    name: "vue: prefixed is, components and SVG names are handled",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <tr is="vue:my-row" />\n    <component :is="kind" />\n    <MyThing is="x" />\n    <svg><circle :is="kind" /></svg>\n  </div>\n</template>\n'
  }
];
