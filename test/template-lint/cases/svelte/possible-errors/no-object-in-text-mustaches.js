export const CASES = [
  {
    name: "objects, arrays, functions and classes in text are reported",
    code: '<p>{{ a: 1 }}</p>\n<p>{[1, 2]}</p>\n<p>{() => 1}</p>\n<p>{function () {}}</p>\n<p>{class {}}</p>\n<div title="x{[1]}"></div>\n'
  },
  {
    name: "a whole attribute value and plain values pass",
    code: "<div style={{ a: 1 }} title={[1]}></div>\n<p>{1 + 1}</p>\n"
  }
];
