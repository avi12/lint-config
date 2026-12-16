export const CASES = [
  {
    name: "a string class binding is moved",
    filename: "Case.vue",
    code: "<template>\n  <div :class=\"'static'\" />\n</template>\n"
  },
  {
    name: "array and object entries are moved next to an existing class",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <p class="a" :class="[\'b\', dynamic]" />\n    <p :class="{ c: true, d: isD }" />\n    <p :class="[dynamic, \'e\']" />\n    <p :class="[{ f: true }, x]" />\n    <p :class="[\'g\']" />\n  </div>\n</template>\n'
  },
  {
    name: "template literal parts are reported without a fix",
    filename: "Case.vue",
    code: '<template>\n  <p :class="`static ${dynamic} other`" />\n</template>\n'
  },
  {
    name: "dynamic classes and .prop modifiers are allowed",
    filename: "Case.vue",
    code: '<template>\n  <p :class="dynamic" :class.prop="\'x\'" />\n</template>\n'
  }
];
