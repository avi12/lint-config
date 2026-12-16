import { fileURLToPath } from "node:url";

const KIT_PROJECT = new URL("../../../fixtures/sveltekit/", import.meta.url);

/** An absolute path inside the fixture SvelteKit project, so route detection sees a real `src/routes` file */
function kitFile(relative) {
  return fileURLToPath(new URL(relative, KIT_PROJECT));
}

const COMPONENT = kitFile("src/lib/Nav.svelte");

export const CASES = [
  {
    name: "goto, pushState and replaceState without resolve",
    filename: COMPONENT,
    code: "<script>\n  import { goto, pushState, replaceState } from '$app/navigation';\n  goto('/about');\n  pushState('/x', {});\n  replaceState('/y', {});\n  pushState('', {});\n  replaceState(``, {});\n</script>\n"
  },
  {
    name: "resolve in its many shapes passes",
    filename: COMPONENT,
    code: "<script>\n  import { goto } from '$app/navigation';\n  import { resolve } from '$app/paths';\n  import * as paths from '$app/paths';\n  const target = resolve('/a');\n  const routes = { home: resolve('/'), list: [resolve('/b')] };\n  goto(resolve('/about'));\n  goto(target);\n  goto(paths.resolve('/c'));\n  goto(routes.home);\n  goto(routes.list[0]);\n  goto(true ? resolve('/d') : target);\n  goto(true ? resolve('/d') : '/e');\n</script>\n"
  },
  {
    name: "links",
    filename: COMPONENT,
    code: "<script>\n  import { resolve } from '$app/paths';\n  const href = '/x';\n  const items = [{ url: resolve('/a') }, { url: resolve('/b') }];\n  const bad = [{ url: '/a' }];\n</script>\n\n<a href=\"/about\">a</a>\n<a href={resolve('/about')}>b</a>\n<a href=\"https://example.com\">c</a>\n<a href=\"#top\">d</a>\n<a href={undefined}>e</a>\n<a href={null}>f</a>\n<a {href}>g</a>\n<a href=\"/ext\" rel=\"noopener external\">h</a>\n<a href=\"/ext\" rel={`no${'opener'} external`}>i</a>\n<a href={'http://x' + href}>j</a>\n{#each items as item}<a href={item.url}>k</a>{/each}\n{#each items as { url }}<a href={url}>l</a>{/each}\n{#each bad as item}<a href={item.url}>m</a>{/each}\n<div href=\"/x\"></div>\n<a href={`#${href}`}>n</a>\n"
  },
  {
    name: "ignore options",
    filename: COMPONENT,
    options: [
      {
        ignoreGoto: true,
        ignoreLinks: true,
        ignorePushState: true,
        ignoreReplaceState: true
      }
    ],
    code: "<script>\n  import { goto, pushState, replaceState } from '$app/navigation';\n  goto('/about');\n  pushState('/x', {});\n  replaceState('/y', {});\n</script>\n\n<a href=\"/about\">a</a>\n"
  },
  {
    name: "without SvelteKit the rule does not run",
    code: "<script>\n  import { goto } from '$app/navigation';\n  goto('/about');\n</script>\n\n<a href=\"/about\">a</a>\n"
  }
];
