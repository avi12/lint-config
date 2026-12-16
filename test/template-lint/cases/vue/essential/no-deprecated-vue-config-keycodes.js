export const CASES = [
  {
    name: "Vue.config.keyCodes is reported",
    filename: "Case.vue",
    code: `<script>
Vue.config.keyCodes = { f1: 112 };
const codes = Vue?.config.keyCodes;
</script>
`
  },
  {
    name: "other config keys are allowed",
    filename: "Case.vue",
    code: `<script>
Vue.config.silent = true;
app.config.keyCodes = {};
</script>
`
  }
];
