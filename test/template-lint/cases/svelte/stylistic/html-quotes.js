export const CASES = [
  {
    name: "single quotes become double",
    options: [{ prefer: "double" }],
    code: "<div class='box' title='a \"b\"' id=\"x\"></div>\n"
  },
  {
    name: "unquoted values get quoted",
    options: [{ prefer: "double" }],
    code: "<div class=box data-y=a/b></div>\n"
  },
  {
    name: "dynamic values stay unquoted by default",
    options: [{ prefer: "double" }],
    code: '<script>\n  let value = 1;\n</script>\n\n<input value="{value}" class={value} style:color="{value}" />\n<input bind:value="{value}" />\n'
  },
  {
    name: "single preference",
    options: [{ prefer: "single" }],
    code: '<div class="box" title="it\'s" id=x></div>\n'
  },
  {
    name: "dynamic quoted",
    options: [
      {
        prefer: "double",
        dynamic: {
          quoted: true
        }
      }
    ],
    code: "<script>\n  let value = 1;\n</script>\n\n<input value={value} class='{value}' on:click={() => value++} />\n"
  },
  {
    name: "avoid invalid unquoted in HTML",
    options: [
      {
        prefer: "double",
        dynamic: {
          avoidInvalidUnquotedInHTML: true
        }
      }
    ],
    code: '<script>\n  let value = 1;\n</script>\n\n<input value="{value}" title="{value + 1}" on:click="{() => value++}" />\n'
  },
  {
    name: "default options and shorthand directives pass",
    code: '<script>\n  let value = 1;\n</script>\n\n<input bind:value class:value title="a" />\n'
  }
];
