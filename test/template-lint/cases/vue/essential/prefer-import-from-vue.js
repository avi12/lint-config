export const CASES = [
  {
    name: "imports from @vue packages are reported and fixed",
    filename: "Case.vue",
    code: `<script>
import { ref, computed } from "@vue/reactivity";
import { createApp } from "@vue/runtime-dom";
export { ref } from "@vue/runtime-core";
export * from "@vue/runtime-core";
</script>
`
  },
  {
    name: "names vue does not export are not fixed or not reported",
    filename: "Case.vue",
    code: `<script>
import * as shared from "@vue/shared";
import { isArray } from "@vue/shared";
import { ref, unknownThing } from "@vue/reactivity";
</script>
`
  },
  {
    name: "imports from vue are allowed",
    filename: "Case.vue",
    code: `<script>
import { ref } from "vue";
</script>
`
  }
];
