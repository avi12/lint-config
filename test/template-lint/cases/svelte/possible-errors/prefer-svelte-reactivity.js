export const CASES = [
  {
    name: "mutated built-in instances are reported",
    code: '<script lang="ts">\n  let count = $state(0);\n  const date = new Date();\n  date.setFullYear(2000);\n  const map = new Map();\n  map.set(1, 2);\n  const set = new Set();\n  set.add(1);\n  const url = new URL("https://a.b");\n  url.hash = "x";\n  const params = new URLSearchParams();\n  params.append("a", "b");\n</script>\n\n<p>{count}{date}{map}{set}{url}{params}</p>\n'
  },
  {
    name: "a plain JavaScript script is checked too",
    code: "<script>\n  let count = $state(0);\n  const map = new Map();\n  map.set(1, 2);\n</script>\n\n<p>{count}{map}</p>\n"
  },
  {
    name: "unmutated instances pass",
    code: '<script lang="ts">\n  let count = $state(0);\n  const date = new Date();\n  const map = new Map([[1, 2]]);\n  const url = new URL("https://a.b");\n  const hash = url.hash;\n</script>\n\n<p>{count}{date.getTime()}{map.get(1)}{hash}</p>\n'
  },
  {
    name: "exported instances in a svelte module are reported",
    filename: "Case.svelte.ts",
    code: 'const shared = new Map();\nconst local = new Set();\n\nexport const date = new Date();\nexport { shared };\nexport default new URL("https://a.b");\n\nlocal.has(1);\n'
  }
];
