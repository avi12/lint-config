export const CASES = [
  {
    name: "plain click beside exact",
    filename: "Case.vue",
    code: '<template>\n  <button @click="foo" @click.ctrl.exact="bar"></button>\n</template>\n'
  },
  {
    name: "missing exact",
    filename: "Case.vue",
    code: '<template>\n  <button @click="foo" @click.ctrl="bar"></button>\n</template>\n'
  },
  {
    name: "component native",
    filename: "Case.vue",
    code: '<template>\n  <MyComp @click.native="foo" @click.ctrl.native="bar" />\n</template>\n'
  },
  {
    name: "keyboard",
    filename: "Case.vue",
    code: '<template>\n  <input @keyup.enter="a" @keyup.enter.ctrl="b">\n</template>\n'
  }
];
