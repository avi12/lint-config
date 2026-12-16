export const CASES = [
  {
    name: "default order is enforced",
    code: '<script>\n  let value = \'\';\n  let el;\n  function handler() {}\n</script>\n\n<input on:click={handler} class="a" id="x" bind:value bind:this={el} title="t" alt="b" />\n'
  },
  {
    name: "spread attributes split the sort",
    code: '<script>\n  let props = {};\n</script>\n\n<div title="t" alt="a" {...props} id="x" class="c" data-b="1" data-a="2"></div>\n'
  },
  {
    name: "style, custom properties, class directives and transitions",
    code: '<script>\n  import { fade, fly } from \'svelte/transition\';\n  let on = true;\n</script>\n\n<Comp --b="1" --a="2" class:z={on} class:a={on} style:color="red" style="x" />\n<div out:fade in:fly transition:fade use:fade animate:fly class="c"></div>\n'
  },
  {
    name: "custom order",
    options: [
      {
        order: [
          "id",
          {
            match: ["/^data-/u"],
            sort: "alphabetical"
          },
          ["class", "!/^on/u"]
        ]
      }
    ],
    code: '<div data-z="1" class="c" data-a="2" id="x" onclick="f()"></div>\n'
  },
  {
    name: "sorted attributes pass",
    code: '<div id="x" class="c" alt="a" title="t"></div>\n'
  }
];
