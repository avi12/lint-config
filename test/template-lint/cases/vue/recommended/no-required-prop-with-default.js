export const CASES = [
  {
    name: "a required options prop with a default is reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  props: {\n    name: {\n      type: String,\n      required: true,\n      default: "x"\n    },\n    other: {\n      type: String,\n      required: false,\n      default: "y"\n    }\n  }\n};\n</script>\n'
  },
  {
    name: "autofix makes an options prop optional",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  props: {\n    name: {\n      type: String,\n      required: true,\n      default: "x"\n    }\n  }\n};\n</script>\n',
    options: [{ autofix: true }]
  },
  {
    name: "withDefaults on a type literal is reported",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nwithDefaults(defineProps<{ name: string; age?: number }>(), {\n  name: "x",\n  age: 1\n});\n</script>\n'
  },
  {
    name: "autofix adds the question mark on an interface prop",
    filename: "Case.vue",
    code: '<script setup lang="ts">\ninterface Props {\n  name: string;\n  title: string;\n}\nconst props = withDefaults(defineProps<Props>(), {\n  name: "x"\n});\n</script>\n',
    options: [{ autofix: true }]
  },
  {
    name: "a destructured default is reported",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nconst { name = "x" } = defineProps<{ name: string }>();\n</script>\n',
    options: [{ autofix: true }]
  },
  {
    name: "a runtime object defineProps with withDefaults is reported",
    filename: "Case.vue",
    code: '<script setup>\nconst props = withDefaults(defineProps({ name: { type: String, required: true } }), { name: "x" });\n</script>\n'
  },
  {
    name: "optional props are allowed",
    filename: "Case.vue",
    code: '<script setup lang="ts">\nwithDefaults(defineProps<{ name?: string; age: number }>(), {\n  name: "x"\n});\n</script>\n'
  }
];
