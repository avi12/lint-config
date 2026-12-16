export const CASES = [
  {
    name: "duplicate style properties are reported",
    code: '<script lang="ts">\n  let isOn = $state(false);\n</script>\n\n<div style="color: red; color: blue" style:color="green"></div>\n<div style="background: red; {isOn ? \'background: blue\' : `background: ${1}`}"></div>\n'
  },
  {
    name: "distinct properties pass",
    code: '<div style="color: red; background: blue" style:margin="0"></div>\n'
  }
];
