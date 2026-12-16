export const CASES = [
  {
    name: "a multiline first attribute beside the name is moved below",
    code: '<div class="a"\n  id="b"></div>\n'
  },
  {
    name: "a singleline first attribute below the name is moved beside",
    code: '<div\n  class="a" id="b"></div>\n'
  },
  {
    name: "well-placed attributes pass",
    code: '<div class="a" id="b"></div>\n<div\n  class="a"\n  id="b"\n></div>\n'
  },
  {
    name: "options flip both layouts",
    options: [
      {
        multiline: "beside",
        singleline: "below"
      }
    ],
    code: '<div class="a" id="b"></div>\n<div\n  class="a"\n  id="b"\n></div>\n'
  }
];
