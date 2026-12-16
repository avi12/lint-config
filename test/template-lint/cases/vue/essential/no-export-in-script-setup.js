export const CASES = [
  {
    name: "exports in script setup are reported",
    filename: "Case.vue",
    code: `<script setup lang="ts">
export const a = 1;
export { b } from "./b";
export * from "./c";
export default {};
</script>
`
  },
  {
    name: "type exports and exports in a normal script are allowed",
    filename: "Case.vue",
    code: `<script lang="ts">
export const a = 1;
</script>
<script setup lang="ts">
export type Foo = string;
export interface Bar {}
export type { Baz } from "./baz";
</script>
`
  }
];
