export const CASES = [
  {
    name: "an unused registered component is reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  components: { TheButton, OtherThing, "kebab-item": KebabItem }\n};\n</script>\n\n<template>\n  <div>\n    <the-button />\n  </div>\n</template>\n'
  },
  {
    name: "components used through is pass",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  components: { FooBar, BazQux }\n};\n</script>\n\n<template>\n  <div>\n    <component is="FooBar" />\n    <div is="vue:BazQux" />\n  </div>\n</template>\n'
  },
  {
    name: "a dynamic binding suppresses reports by default",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  components: { FooBar }\n};\n</script>\n\n<template>\n  <div>\n    <component :is="view" />\n  </div>\n</template>\n'
  },
  {
    name: "ignoreWhenBindingPresent false still reports",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  components: { FooBar }\n};\n</script>\n\n<template>\n  <div>\n    <component :is="view" />\n  </div>\n</template>\n',
    options: [{ ignoreWhenBindingPresent: false }]
  }
];
