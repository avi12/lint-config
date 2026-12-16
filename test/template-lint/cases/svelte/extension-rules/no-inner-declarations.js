const PRESET_OPTIONS = ["functions", { blockScopedFunctions: "allow" }];

export const CASES = [
  {
    name: "a block function in strict module code passes with the preset options",
    options: PRESET_OPTIONS,
    code: '<script lang="ts">\n  if (true) {\n    function inner() {}\n    inner();\n  }\n  function outer() {\n    var local = 1;\n    return local;\n  }\n  outer();\n</script>\n'
  },
  {
    name: "nested declarations are reported with both and disallow",
    options: ["both", { blockScopedFunctions: "disallow" }],
    code: '<script lang="ts">\n  if (true) {\n    function inner() {}\n    var nested = 1;\n    inner(nested);\n  }\n  var top = 1;\n  function outer() {\n    if (top) {\n      var deep = 2;\n      return deep;\n    }\n  }\n  class Holder {\n    static {\n      if (top) {\n        var held = 1;\n      }\n    }\n  }\n  outer(Holder);\n</script>\n'
  },
  {
    name: "a svelte module is checked too",
    filename: "Case.svelte.ts",
    options: ["both", { blockScopedFunctions: "disallow" }],
    code: "if (Math.random()) {\n  var nested = 1;\n  console.log(nested);\n}\n"
  }
];
