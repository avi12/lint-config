export const CASES = [
  {
    name: "slots used as values are reported",
    filename: "Case.vue",
    code: `<script>
export default {
  render(h) {
    const children = this.$slots.default;
    const list = [...this.$slots.default];
    const first = this.$slots.default[0];
    let other;
    other = this.$slots.other;
    const copy = other;
    return h("div", copy);
  }
};
</script>
`
  },
  {
    name: "slots called as functions are allowed",
    filename: "Case.vue",
    code: `<script>
export default {
  render(h) {
    const children = this.$slots.default();
    const vm = this;
    return h("div", vm.$slots.default?.());
  }
};
</script>
`
  }
];
