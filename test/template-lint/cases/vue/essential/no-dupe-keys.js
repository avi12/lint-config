export const CASES = [
  {
    name: "duplicate keys across option groups are reported",
    filename: "Case.vue",
    code: `<script>
export default {
  props: ["foo"],
  computed: {
    foo() {
      return 1;
    }
  },
  data() {
    return { foo: 1, bar: 2 };
  },
  methods: {
    bar() {}
  },
  setup() {
    return { baz: 1 };
  },
  asyncData() {
    return { baz: 2 };
  }
};
</script>
`
  },
  {
    name: "custom groups are checked",
    filename: "Case.vue",
    code: `<script>
export default {
  data() {
    return { foo: 1 };
  },
  asyncData() {
    return { foo: 2 };
  }
};
</script>
`,
    options: [{ groups: ["asyncData"] }]
  },
  {
    name: "script setup variables clashing with props and models are reported",
    filename: "Case.vue",
    code: `<script setup lang="ts">
const props = defineProps<{ foo: string; bar: number }>();
const foo = 1;
const bar = props.bar;
const model = defineModel("foo");
const other = defineModel("other");
const otherAlias = 2;
function other2() {}
</script>
`
  },
  {
    name: "a model clashing with a declared variable is reported",
    filename: "Case.vue",
    code: `<script setup>
defineProps(["a"]);
defineModel("count");
const count = 1;
</script>
`
  },
  {
    name: "destructured props and toRefs are allowed",
    filename: "Case.vue",
    code: `<script setup>
import { toRefs } from "vue";
const props = defineProps({ foo: String, bar: Number });
const { foo } = toRefs(props);
const { bar: renamed } = props;
</script>
`
  },
  {
    name: "a getter and setter pair is allowed",
    filename: "Case.vue",
    code: `<script>
export default {
  computed: {
    get foo() {
      return 1;
    },
    set foo(value) {}
  }
};
</script>
`
  }
];
