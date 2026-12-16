export const CASES = [
  {
    name: "inline-template is reported",
    filename: "Case.vue",
    code: "<template>\n  <my-comp inline-template><p>x</p></my-comp>\n</template>\n"
  },
  {
    name: "a bound inline-template is allowed",
    filename: "Case.vue",
    code: '<template>\n  <my-comp :inline-template="x" />\n</template>\n'
  }
];
