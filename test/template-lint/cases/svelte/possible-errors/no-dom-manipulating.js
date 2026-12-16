export const CASES = [
  {
    name: "DOM manipulation through a bind:this element is reported",
    code: '<script lang="ts">\n  let element: HTMLDivElement;\n  let other: HTMLElement;\n\n  function change() {\n    element.remove();\n    element?.appendChild(document.createElement("p"));\n    element.innerHTML = "x";\n    other.textContent = "y";\n  }\n</script>\n\n<div bind:this={element}></div>\n<svelte:element this="p" bind:this={other}></svelte:element>\n<button onclick={change}>x</button>\n'
  },
  {
    name: "reading the DOM passes",
    code: '<script lang="ts">\n  let element: HTMLDivElement;\n\n  function read() {\n    return element.textContent + element.getAttribute("id");\n  }\n</script>\n\n<div bind:this={element}></div>\n<button onclick={read}>x</button>\n'
  }
];
