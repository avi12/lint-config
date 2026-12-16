export const CASES = [
  {
    name: "this in a prop default factory is reported",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  props: {\n    a: String,\n    b: {\n      default() {\n        return this.a;\n      }\n    },\n    c: {\n      default: function () {\n        const f = () => this.a;\n        return f();\n      }\n    }\n  }\n};\n</script>\n"
  },
  {
    name: "Function props, nested functions and arrows are allowed",
    filename: "Case.vue",
    code: "<script>\nexport default {\n  props: {\n    a: {\n      type: Function,\n      default() {\n        return this.b;\n      }\n    },\n    b: {\n      type: [String, Function],\n      default() {\n        return this.c;\n      }\n    },\n    c: {\n      default() {\n        return function () {\n          return this;\n        };\n      }\n    },\n    d: {\n      default: (props) => props.a\n    }\n  }\n};\n</script>\n"
  }
];
