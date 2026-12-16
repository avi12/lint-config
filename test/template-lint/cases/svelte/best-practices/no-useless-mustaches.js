export const CASES = [
  {
    name: "string literal mustaches are reported and fixed",
    code: "<p>{'hello'} {\"<tag>\"} {`template`}</p>\n<div title={'plain'} class=\"{'quoted'}\" data-a='{\"single\"}' style:color={'red'}></div>\n"
  },
  {
    name: "mustaches with escapes or comments are reported but not fixed",
    code: "<p>{'a\\nb'} {'x' /* note */} {' padded '}</p>\n"
  },
  {
    name: "ignoreIncludesComment and ignoreStringEscape skip those mustaches",
    options: [
      {
        ignoreIncludesComment: true,
        ignoreStringEscape: true
      }
    ],
    code: "<p>{'a\\nb'} {'x' /* note */} {'plain'}</p>\n"
  },
  {
    name: "non-string, braced and multiline values pass",
    code: "<p>{1} {`a${1}`} {'{brace}'} {`line\nbreak`} {@html '<b>raw</b>'}</p>\n"
  }
];
