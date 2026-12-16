const OPTIONS = [{ indent: 2 }];

export const CASES = [
  {
    name: "well indented script, template and style pass",
    options: OPTIONS,
    code: '<script lang="ts">\n  import { onMount } from "svelte";\n  interface Props {\n    name: string;\n    count?: number;\n  }\n  type Pair = [\n    string,\n    number\n  ];\n  let { name, count = 0 }: Props = $props();\n  const items = [\n    1,\n    2\n  ];\n  function add(value: number): number {\n    if (value > 1) {\n      return value;\n    }\n    switch (value) {\n      case 1:\n        return 2;\n      default:\n        return 3;\n    }\n  }\n  onMount(() => {\n    count = add(\n      items.length\n    );\n  });\n</script>\n\n<div\n  class="box"\n  title={name}\n>\n  {#if count > 1}\n    <p>{name}</p>\n  {:else if count}\n    <span>{count}</span>\n  {:else}\n    <b>none</b>\n  {/if}\n  {#each items as item (item)}\n    <i>{item}</i>\n  {/each}\n  {#await Promise.resolve(1)}\n    <p>wait</p>\n  {:then value}\n    <p>{value}</p>\n  {/await}\n  {#snippet row(text)}\n    <p>{text}</p>\n  {/snippet}\n  {@render row(\n    name\n  )}\n</div>\n\n<style>\n  .box {\n    color: red;\n  }\n</style>\n'
  },
  {
    name: "bad script indentation is reported and fixed",
    options: OPTIONS,
    code: '<script lang="ts">\nimport { onMount } from "svelte";\n    interface Props {\n  name: string;\n      }\n  enum Kind {\n        A,\n   B\n  }\n  const value = {\n      key: 1,\n    other: [\n  2\n    ]\n  };\n  function run(): void {\n        for (const item of [1]) {\n    console.log(item);\n        }\n    try {\n  run();\n    } catch {\n      // ignore\n    }\n  }\n  class Box<T> implements Props {\n      name = "";\n    method(arg: T): T {\n  return arg;\n    }\n  }\n  onMount(run);\n</script>\n'
  },
  {
    name: "bad template indentation is reported and fixed",
    options: OPTIONS,
    code: '<script>\n  let count = 0;\n</script>\n\n<div\n      class="box"\n  on:click={() => count++}\n    >\n<p>{count}</p>\n      {#if count}\n  <span>yes</span>\n        {:else}\n      <span>no</span>\n    {/if}\n  {#each [1, 2] as item}\n        <i>{item}</i>\n{/each}\n    {#key count}\n  <b>{count}</b>\n      {/key}\n  {\n      count\n  }\n  {@html\n  "<b></b>"}\n</div>\n<svelte:window\n    on:resize={() => count++}\n/>\n'
  },
  {
    name: "style contents are left alone",
    options: OPTIONS,
    code: "<div></div>\n\n<style>\n.box {\n      color: red;\n}\n    p {\n  margin: 0;\n    }\n</style>\n"
  },
  {
    name: "tab indent reports unexpected character",
    options: [{ indent: "tab" }],
    code: "<script>\n  const value = 1;\n\tconst other = 2;\n</script>\n\n<div>\n    <p>{value}</p>\n</div>\n"
  },
  {
    name: "spaces found where tabs expected and vice versa",
    options: OPTIONS,
    code: "<script>\n\tconst value = 1;\n</script>\n\n<div>\n\t<p>{value}</p>\n</div>\n"
  },
  {
    name: "default options with indentScript false, switchCase and aligned attributes",
    options: [
      {
        indent: 4,
        indentScript: false,
        switchCase: 0,
        alignAttributesVertically: true
      }
    ],
    code: '<script>\n  const value = 1;\nswitch (value) {\ncase 1:\n  break;\n  default:\n}\n</script>\n\n<div class="a"\n     id="b"\n  title="c">\n  <p>{value}</p>\n</div>\n'
  },
  {
    name: "ignoredNodes skips the listed node",
    options: [
      {
        indent: 2,
        ignoredNodes: ["SvelteElement"]
      }
    ],
    code: "<div>\n      <p>x</p>\n</div>\n"
  },
  {
    name: "comments and multiline expressions",
    options: OPTIONS,
    code: "<script>\n  const total =\n  1 +\n      2;\n      // comment\n  const fn = async (\n  first,\n    second\n  ) => {\n  await first;\n    return second ? first\n  : second;\n  };\n  /* block */\n  export { total, fn };\n</script>\n"
  },
  {
    name: "a svelte.ts module is not checked",
    filename: "Case.svelte.ts",
    options: OPTIONS,
    code: "export const value = {\n        key: 1\n};\n"
  },
  {
    name: "module script imports and re-exports with attributes",
    options: OPTIONS,
    code: '<script module lang="ts">\n  import Def, {\n      named,\n    other\n  } from "./a.js";\n  export {\n  named\n  } from "./b.json" with {\n      type: "json"\n  };\n  export * as all from "./c.js";\n</script>\n\n<p>{Def}{other}</p>\n'
  }
];
