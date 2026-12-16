export const CASES = [
  {
    name: "watch after await is reported unless its stop handle is kept",
    filename: "Case.vue",
    code: `<script>
import { watch, watchEffect } from "vue";
export default {
  async setup() {
    await doSomething();
    watch(foo, () => {});
    watchEffect(() => {});
    const stop = watch(bar, () => {});
  }
};
</script>
`
  },
  {
    name: "watch before await is allowed",
    filename: "Case.vue",
    code: `<script>
import { watch } from "vue";
export default {
  async setup() {
    watch(foo, () => {});
    await doSomething();
  }
};
</script>
`
  }
];
