export const CASES = [
  {
    name: "expose after await in setup is reported",
    filename: "Case.vue",
    code: `<script>
import { watch } from "vue";
export default {
  async setup(props, { expose }) {
    expose({ a: 1 });
    await doSomething();
    expose({ b: 2 });
  }
};
</script>
`
  },
  {
    name: "context.expose after await is reported",
    filename: "Case.vue",
    code: `<script>
export default {
  async setup(props, context) {
    await doSomething();
    context.expose();
  }
};
</script>
`
  },
  {
    name: "defineExpose after await in script setup is reported",
    filename: "Case.vue",
    code: `<script setup>
await doSomething();
defineExpose({ a: 1 });
</script>
`
  },
  {
    name: "expose before await and inside nested functions is allowed",
    filename: "Case.vue",
    code: `<script>
export default {
  async setup(props, { expose }) {
    expose({ a: 1 });
    await doSomething();
    const later = () => expose({});
  }
};
</script>
`
  }
];
