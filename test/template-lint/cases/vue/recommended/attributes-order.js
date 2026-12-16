export const CASES = [
  {
    name: "valid",
    filename: "Case.vue",
    code: '<template>\n  <div v-if="a" id="b" ref="c" v-model="d" class="e" @click="f"></div>\n</template>\n'
  },
  {
    name: "out of order fixes",
    filename: "Case.vue",
    code: '<template>\n  <div class="a" v-if="b" @click="c" id="d"></div>\n</template>\n'
  },
  {
    name: "v-bind object suggestion",
    filename: "Case.vue",
    code: '<template>\n  <div v-bind="obj" class="a" v-if="b"></div>\n</template>\n'
  },
  {
    name: "alphabetical",
    filename: "Case.vue",
    code: '<template>\n  <div class="a" alt="b"></div>\n</template>\n',
    options: [{ alphabetical: true }]
  },
  {
    name: "custom order",
    filename: "Case.vue",
    code: '<template>\n  <div @click="a" v-if="b"></div>\n</template>\n',
    options: [{ order: ["EVENTS", "CONDITIONALS"] }]
  },
  {
    name: "other attr",
    filename: "Case.vue",
    code: '<template>\n  <div class="a" v-if="b"></div>\n</template>\n',
    options: [{ order: ["OTHER_ATTR", "CONDITIONALS"] }]
  },
  {
    name: "custom order fails",
    filename: "Case.vue",
    code: '<template>\n  <div v-if="b" @click="a"></div>\n</template>\n',
    options: [{ order: ["EVENTS", "CONDITIONALS"] }]
  },
  {
    name: "grouped other attr fails",
    filename: "Case.vue",
    code: '<template>\n  <div v-if="b" class="a"></div>\n</template>\n',
    options: [{ order: [["OTHER_ATTR", "EVENTS"], "CONDITIONALS"] }]
  },
  {
    name: "sortLineLength",
    filename: "Case.vue",
    code: '<template>\n  <div class="aaaa" id="b" title="cc"></div>\n</template>\n',
    options: [{ sortLineLength: true }]
  },
  {
    name: "ignoreVBindObject",
    filename: "Case.vue",
    code: '<template>\n  <div v-bind="obj" v-if="b"></div>\n</template>\n',
    options: [{ ignoreVBindObject: true }]
  },
  {
    name: "same name alphabetical",
    filename: "Case.vue",
    code: '<template>\n  <div :class="a" class="b"></div>\n</template>\n',
    options: [{ alphabetical: true }]
  }
];
