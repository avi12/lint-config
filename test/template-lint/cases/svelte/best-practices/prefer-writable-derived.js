export const CASES = [
  {
    name: "state synced by an effect is reported",
    code: '<script lang="ts">\n  let { value } = $props();\n  let copy = $state(value);\n  let early = $state(value);\n  $effect(() => {\n    copy = value;\n  });\n  $effect.pre(() => {\n    early = value * 2;\n  });\n</script>\n\n<p>{copy}{early}</p>\n'
  },
  {
    name: "effects that do more than one assignment pass",
    code: '<script lang="ts">\n  let { value } = $props();\n  let copy = $state(value);\n  let plain = value;\n  $effect(() => {\n    copy = value;\n    console.log(copy);\n  });\n  $effect(() => {\n    plain = value;\n  });\n</script>\n\n<p>{copy}{plain}</p>\n'
  }
];
