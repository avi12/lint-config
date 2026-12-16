export const CASES = [
  {
    name: "longform is reported",
    filename: "Case.vue",
    code: '<template>\n  <div v-on:click="go" @input="go" />\n</template>\n',
    options: ["shorthand"]
  },
  {
    name: "shorthand is reported with longform",
    filename: "Case.vue",
    code: '<template>\n  <div @click="go" v-on:input="go" />\n</template>\n',
    options: ["longform"]
  }
];
