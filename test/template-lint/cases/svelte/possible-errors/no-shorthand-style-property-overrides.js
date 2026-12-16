export const CASES = [
  {
    name: "a shorthand after its longhand is reported",
    code: '<div style="margin-top: 0; margin: 1px"></div>\n<div style:padding-left="0" style:padding="1px"></div>\n<div style="-webkit-transition-delay: 1s; -webkit-transition: none"></div>\n'
  },
  {
    name: "a longhand after its shorthand passes",
    code: '<div style="margin: 1px; margin-top: 0"></div>\n'
  }
];
