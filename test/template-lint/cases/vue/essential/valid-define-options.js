export const CASES = [
  {
    name: "missing options, type arguments and disallowed keys are reported",
    filename: "Case.vue",
    code: `<script setup lang="ts">
defineOptions<{ name: string }>();
</script>
`
  },
  {
    name: "props, emits, expose and slots in options are reported",
    filename: "Case.vue",
    code: `<script setup>
defineOptions({ props: {}, emits: [], expose: [], slots: {} });
</script>
`
  },
  {
    name: "referencing a local variable is reported",
    filename: "Case.vue",
    code: `<script setup>
const name = getName();
defineOptions({ name });
</script>
`
  },
  {
    name: "calling defineOptions twice is reported",
    filename: "Case.vue",
    code: `<script setup>
defineOptions({ name: "a" });
defineOptions({ inheritAttrs: false });
</script>
`
  },
  {
    name: "imports, literals and module-level values are allowed",
    filename: "Case.vue",
    code: `<script>
const outer = "x";
</script>
<script setup>
import { name } from "./names";
const literal = "y";
defineOptions({ name, other: literal, outer });
</script>
`
  }
];
