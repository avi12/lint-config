export const CASES = [
  {
    name: "an unused prop is not reported without type information",
    code: '<script lang="ts">\n  interface Props {\n    name: string;\n    unused: number;\n  }\n  let { name }: Props = $props();\n</script>\n\n<p>{name}</p>\n'
  },
  {
    name: "used props pass",
    code: '<script lang="ts">\n  let { name }: { name: string } = $props();\n</script>\n\n<p>{name}</p>\n'
  }
];
