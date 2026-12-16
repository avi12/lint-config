const DIRECTIVES =
  "<script>\n  let value = 1;\n</script>\n\n<!-- eslint-disable -->\n<p>{value}</p>\n<!-- eslint-enable -->\n<!-- eslint-disable svelte/no-at-html-tags, svelte/indent -- reason -->\n<!-- eslint-enable svelte/indent -->\n<p>{value}</p><!-- eslint-disable-line -->\n<!-- eslint-disable-next-line svelte/comment-directive -->\n<p>{value}</p>\n<!-- eslint-disable-line\n  multi -->\n<!-- just a comment -->\n";

export const CASES = [
  {
    name: "directives report nothing by default",
    code: DIRECTIVES
  },
  {
    name: "unused directives are reported when asked",
    options: [{ reportUnusedDisableDirectives: true }],
    code: DIRECTIVES
  },
  {
    name: "an enable after a disable makes the enable used",
    options: [{ reportUnusedDisableDirectives: true }],
    code: "<!-- eslint-enable -->\n<!-- eslint-disable -->\n<p>a</p>\n"
  },
  {
    name: "a svelte module has no template directives",
    filename: "Case.svelte.ts",
    options: [{ reportUnusedDisableDirectives: true }],
    code: "export const value = 1;\n"
  }
];
