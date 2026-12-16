export const CASES = [
  {
    name: "computed properties read in data are reported",
    filename: "Case.vue",
    code: `<script>
export default {
  data() {
    const vm = this;
    return { a: this.total, b: vm.total };
  },
  computed: {
    total() {
      return 1;
    }
  }
};
</script>
`
  },
  {
    name: "props and nested functions in data are allowed",
    filename: "Case.vue",
    code: `<script>
export default {
  props: ["value"],
  data() {
    return { a: this.value, b: () => this.total };
  },
  computed: {
    total() {
      return 1;
    }
  }
};
</script>
`
  }
];
