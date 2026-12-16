export const CASES = [
  {
    name: "async work in options computed properties is reported",
    filename: "Case.vue",
    code: `<script>
export default {
  computed: {
    async a() {
      return await fetch();
    },
    b() {
      return fetch().then(value => value);
    },
    c() {
      setTimeout(() => {}, 0);
      return new Promise(() => {});
    },
    d: {
      get() {
        this.$nextTick(() => {});
        return Promise.resolve(1);
      }
    }
  }
};
</script>
`
  },
  {
    name: "async work in computed() in script setup is reported",
    filename: "Case.vue",
    code: `<script setup>
import { computed } from "vue";
const a = computed(async () => await load());
const b = computed(() => load().then(x => x));
</script>
`
  },
  {
    name: "ignoredObjectNames skips chains rooted at them",
    filename: "Case.vue",
    code: `<script>
export default {
  computed: {
    a() {
      return z.object().catch(() => null);
    },
    b() {
      return other.catch(() => null);
    }
  }
};
</script>
`,
    options: [{ ignoredObjectNames: ["z"] }]
  },
  {
    name: "synchronous computed properties are allowed",
    filename: "Case.vue",
    code: `<script>
export default {
  computed: {
    a() {
      return this.b * 2;
    }
  },
  methods: {
    async load() {
      await fetch();
    }
  }
};
</script>
`
  }
];
