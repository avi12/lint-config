export const CASES = [
  {
    name: "same-name attributes become shorthand",
    options: [{ prefer: "always" }],
    code: "<script>\n  let src = '';\n  let alt = '';\n  let title = '';\n</script>\n\n<img src={src} alt=\"{alt}\" title='{title}' />\n"
  },
  {
    name: "different names and shorthand pass",
    options: [{ prefer: "always" }],
    code: "<script>\n  let src = '';\n</script>\n\n<img {src} alt={src} title=\"x {src}\" />\n"
  },
  {
    name: "never prefers the regular form",
    options: [{ prefer: "never" }],
    code: "<script>\n  let src = '';\n</script>\n\n<img {src} alt={src} />\n"
  },
  {
    name: "default is always",
    code: "<script>\n  let src = '';\n</script>\n\n<img src={src} />\n"
  }
];
