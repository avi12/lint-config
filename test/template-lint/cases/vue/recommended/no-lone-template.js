export const CASES = [
  {
    name: "a lone template is reported",
    filename: "Case.vue",
    code: "<template>\n  <div>\n    <template><span>x</span></template>\n  </div>\n</template>\n"
  },
  {
    name: "v-if and slot templates pass",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <template v-if="a"><span>x</span></template>\n    <template #foo><span>y</span></template>\n    <template slot="bar"><span>z</span></template>\n  </div>\n</template>\n'
  },
  {
    name: "an id template is reported by default",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <template id="x"><span>x</span></template>\n  </div>\n</template>\n'
  },
  {
    name: "ignoreAccessible lets id and ref through",
    filename: "Case.vue",
    code: '<template>\n  <div>\n    <template id="x"><span>x</span></template>\n    <template :ref="r"><span>y</span></template>\n    <template class="c"><span>z</span></template>\n  </div>\n</template>\n',
    options: [
      {
        ignoreAccessible: true
      }
    ]
  }
];
