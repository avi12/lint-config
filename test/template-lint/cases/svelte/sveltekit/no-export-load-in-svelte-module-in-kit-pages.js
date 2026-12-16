import { fileURLToPath } from "node:url";

const KIT_PROJECT = new URL("../../../fixtures/sveltekit/", import.meta.url);

/** An absolute path inside the fixture SvelteKit project, so route detection sees a real `src/routes` file */
function kitFile(relative) {
  return fileURLToPath(new URL(relative, KIT_PROJECT));
}

const MODULE_LOAD =
  '<script context="module">\n  export function load() {}\n  export const load2 = 1;\n  export const load = () => {};\n</script>\n\n<script>\n  export function load() {}\n</script>\n';

export const CASES = [
  {
    name: "load exported from a page module script",
    filename: kitFile("src/routes/+page.svelte"),
    code: MODULE_LOAD
  },
  {
    name: "layout and error pages too",
    filename: kitFile("src/routes/about/+layout.svelte"),
    code: "<script module>\n  export function load() {}\n</script>\n"
  },
  {
    name: "error page",
    filename: kitFile("src/routes/+error.svelte"),
    code: "<script module>\n  export const load = 1;\n</script>\n"
  },
  {
    name: "a component outside routes is ignored",
    filename: kitFile("src/lib/Thing.svelte"),
    code: MODULE_LOAD
  },
  {
    name: "a route without SvelteKit installed is ignored",
    filename: "src/routes/+page.svelte",
    code: MODULE_LOAD
  }
];
