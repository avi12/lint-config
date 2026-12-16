export const CASES = [
  {
    name: "arrow watchers are reported",
    filename: "Case.vue",
    code: `<script>
export default {
  watch: {
    foo: () => {},
    bar: { handler: () => {} },
    baz: [() => {}, { handler: () => {} }, "method"]
  }
};
</script>
`
  },
  {
    name: "function and method watchers are allowed",
    filename: "Case.vue",
    code: `<script>
export default {
  watch: {
    foo() {},
    bar: function () {},
    baz: "method"
  }
};
</script>
`
  }
];
