export const CASES = [
  {
    name: "undeclared template emits are reported",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  emits: [\"a\"]\n};\n</script>\n\n<template>\n  <div @click=\"$emit('a'); $emit('b')\" />\n</template>\n"
  },
  {
    name: "options api this.$emit",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  emits: { a: null },\n  methods: {\n    go() {\n      this.$emit("a");\n      this.$emit("c");\n    }\n  }\n};\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "setup context emit",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  setup(props, { emit }) {\n    emit("x");\n  },\n  data() {\n    return {};\n  }\n};\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "setup context member emit",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  setup(props, ctx) {\n    ctx.emit("y");\n  }\n};\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "no emits option at all",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  methods: {\n    go() {\n      this.$emit("z");\n    }\n  }\n};\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "empty object",
    filename: "Case.vue",
    code: "<script>\nexport default {};\n</script>\n\n<template>\n  <div @click=\"$emit('q')\" />\n</template>\n"
  },
  {
    name: "script setup defineEmits",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nconst emit = defineEmits(["ok"]);\nemit("ok");\nemit("nope");\n</script>\n\n<template>\n  <div @click="emit(\'bad\'); $emit(\'ok\')" />\n</template>\n'
  },
  {
    name: "type defineEmits and defineModel",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nconst emit = defineEmits<{ (e: "a"): void; (e: "b" | "c"): void }>();\nconst model = defineModel();\nemit("a");\nemit("d");\nemit("update:modelValue");\n</script>\n\n<template>\n  <div />\n</template>\n'
  },
  {
    name: "allowProps",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  props: ["onFoo"],\n  methods: {\n    go() {\n      this.$emit("foo");\n      this.$emit("bar");\n    }\n  }\n};\n</script>\n\n<template>\n  <div />\n</template>\n',
    options: [
      {
        allowProps: true
      }
    ]
  },
  {
    name: "ignoreMixins",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  mixins: [m],\n  methods: {\n    go() {\n      this.$emit("foo");\n    }\n  }\n};\n</script>\n\n<template>\n  <div />\n</template>\n',
    options: [
      {
        ignoreMixins: true
      }
    ]
  }
];
