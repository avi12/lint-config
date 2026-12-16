import { fileURLToPath } from "node:url";

const KIT_PROJECT = new URL("../../../fixtures/sveltekit/", import.meta.url);

/** An absolute path inside the fixture SvelteKit project, so route detection sees a real `src/routes` file */
function kitFile(relative) {
  return fileURLToPath(new URL(relative, KIT_PROJECT));
}

export const CASES = [
  {
    name: "legacy exported props on a page",
    filename: kitFile("src/routes/+page.svelte"),
    code: "<script>\n  export let data;\n  export let errors;\n  export let foo;\n  export let { form, bar } = {};\n</script>\n"
  },
  {
    name: "runes props on a page",
    filename: kitFile("src/routes/+page.svelte"),
    code: "<script>\n  let { data, form, params, snapshot, children, extra } = $props();\n</script>\n"
  },
  {
    name: "runes props on a layout",
    filename: kitFile("src/routes/+layout.svelte"),
    code: "<script>\n  let { data, children, error } = $props();\n</script>\n"
  },
  {
    name: "runes props on an error page",
    filename: kitFile("src/routes/+error.svelte"),
    code: "<script>\n  let { error, data } = $props();\n</script>\n"
  },
  {
    name: "module scripts are skipped",
    filename: kitFile("src/routes/+page.svelte"),
    code: "<script module>\n  export let foo = 1;\n</script>\n"
  },
  {
    name: "non-route components are skipped",
    filename: kitFile("src/lib/Card.svelte"),
    code: "<script>\n  let { foo } = $props();\n</script>\n"
  }
];
