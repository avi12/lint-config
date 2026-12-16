export const CASES = [
  {
    name: "raw special elements get the svelte: prefix",
    code: "<head><title>x</title></head>\n<window />\n<body></body>\n"
  },
  {
    name: "svelte: special elements pass",
    code: "<svelte:head><title>x</title></svelte:head>\n<svelte:window />\n"
  }
];
