export const CASES = [
  {
    name: "unknown style directives are reported",
    code: '<div style:colour="red" style:-webkit-foo="1"></div>\n'
  },
  {
    name: "known, custom and prefixed properties pass",
    code: '<div style:color="red" style:--size="1px" style:-webkit-foo="1"></div>\n'
  },
  {
    name: "ignored properties and unignored prefixes",
    options: [
      {
        ignoreProperties: ["colour", "/^bar/"],
        ignorePrefixed: false
      }
    ],
    code: '<div style:colour="red" style:barbaz="1" style:-webkit-foo="1"></div>\n'
  }
];
