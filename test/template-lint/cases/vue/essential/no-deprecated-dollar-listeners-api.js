export const CASES = [
  {
    name: "$listeners in the template and on this is reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  computed: {\n    all() {\n      const vm = this;\n      return [this.$listeners, vm.$listeners];\n    }\n  }\n};\n</script>\n\n<template>\n  <child v-on="$listeners" />\n</template>\n'
  },
  {
    name: "a local $listeners and code outside a component are allowed",
    filename: "Case.vue",
    code: '<script>\nconst other = { a() { return this.$listeners; } };\nexport default {\n  methods: {\n    m($listeners) {\n      return $listeners;\n    }\n  }\n};\n</script>\n\n<template>\n  <div v-for="$listeners in items">{{ $listeners }}</div>\n</template>\n'
  }
];
