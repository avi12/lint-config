export const CASES = [
  {
    name: "a well-formed template passes",
    filename: "Case.vue",
    code: '\n<template>\n  <div id="a">x</div>\n</template>\n'
  },
  {
    name: "an attribute without a value after the equals sign is reported",
    filename: "Case.vue",
    code: "\n<template>\n  <div id=>x</div>\n</template>\n"
  },
  {
    name: "an unknown named character reference is reported",
    filename: "Case.vue",
    code: "\n<template>\n  <div>&nosuch;</div>\n</template>\n"
  },
  {
    name: "a stray end tag is reported",
    filename: "Case.vue",
    code: "\n<template>\n  <div></span></div>\n</template>\n"
  },
  {
    name: "a disabled code is not reported",
    filename: "Case.vue",
    code: "\n<template>\n  <div></span></div>\n</template>\n",
    options: [{ "x-invalid-end-tag": false }]
  },
  {
    name: "a trailing solidus on a div is not reported by default",
    filename: "Case.vue",
    code: "\n<template>\n  <div/>\n</template>\n"
  },
  {
    name: "a trailing solidus is reported when enabled",
    filename: "Case.vue",
    code: "\n<template>\n  <div/>\n</template>\n",
    options: [{ "non-void-html-element-start-tag-with-trailing-solidus": true }]
  }
];
