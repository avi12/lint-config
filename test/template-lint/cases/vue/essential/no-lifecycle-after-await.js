export const CASES = [
  {
    name: "lifecycle hooks after await are reported",
    filename: "Case.vue",
    code: `<script>
import { onMounted, onBeforeUnmount } from "vue";
export default {
  async setup() {
    onMounted(() => {});
    await doSomething();
    onBeforeUnmount(() => {});
    onMounted(() => {}, instance);
  }
};
</script>
`
  },
  {
    name: "hooks before await or not from vue are allowed",
    filename: "Case.vue",
    code: `<script>
import { onMounted } from "vue";
export default {
  async setup() {
    onMounted(() => {});
    await doSomething();
    onUnknown(() => {});
  }
};
</script>
`
  }
];
