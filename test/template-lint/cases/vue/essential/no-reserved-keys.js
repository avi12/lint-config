export const CASES = [
  {
    name: "reserved keys and underscore data keys are reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  props: ["$el"],\n  computed: {\n    $on() {}\n  },\n  data() {\n    return { _secret: 1, ok: 2 };\n  },\n  methods: {\n    $nextTick() {}\n  }\n};\n</script>\n'
  },
  {
    name: "reserved prop names in defineProps are reported",
    filename: "Case.vue",
    code: "<script setup>\ndefineProps({ $data: String, name: String });\n</script>\n"
  },
  {
    name: "custom reserved names and groups apply",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  foo: {\n    bar: 1\n  },\n  methods: {\n    baz() {}\n  }\n};\n</script>\n",
    options: [
      {
        reserved: ["bar", "baz"],
        groups: ["foo"]
      }
    ]
  },
  {
    name: "ordinary keys pass",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  props: ["value"],\n  data: () => ({ count: 0 })\n};\n</script>\n'
  }
];
