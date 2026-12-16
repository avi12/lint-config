export const CASES = [
  {
    name: "$set, $delete, Vue.set and Vue.delete are reported",
    filename: "Case.vue",
    code: '<script>\nexport default {\n  methods: {\n    m() {\n      const vm = this;\n      this.$set(this.a, "b", 1);\n      vm.$delete(this.a, "b");\n      Vue.set(this.a, "b", 1);\n      Vue.delete(this.a, "b");\n    }\n  }\n};\n</script>\n'
  },
  {
    name: "set and del imported from vue are reported",
    filename: "Case.vue",
    code: '<script>\nimport { set, del } from "vue";\nexport default {\n  methods: {\n    m() {\n      set(this.a, "b", 1);\n      del(this.a, "b");\n    }\n  }\n};\n</script>\n'
  },
  {
    name: "script setup calls are reported",
    filename: "Case.vue",
    code: '<script setup>\nimport { set } from "vue";\nVue.set(a, "b", 1);\nset(a, "b", 1);\n</script>\n'
  },
  {
    name: "other objects and outside components are allowed",
    filename: "Case.vue",
    code: '<script>\nfoo.$set(a, "b", 1);\nfunction f() {\n  this.$set(a, "b", 1);\n}\nexport default {\n  methods: {\n    m() {\n      map.set("a", 1);\n    }\n  }\n};\n</script>\n'
  }
];
