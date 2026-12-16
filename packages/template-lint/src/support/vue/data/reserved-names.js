/** Tag names HTML deprecated, which components may not take */
export const DEPRECATED_HTML_ELEMENT_NAMES = new Set([
  "acronym",
  "applet",
  "basefont",
  "bgsound",
  "big",
  "blink",
  "center",
  "dir",
  "font",
  "frame",
  "frameset",
  "isindex",
  "keygen",
  "listing",
  "marquee",
  "menuitem",
  "multicol",
  "nextid",
  "nobr",
  "noembed",
  "noframes",
  "param",
  "plaintext",
  "rb",
  "rtc",
  "spacer",
  "strike",
  "tt",
  "xmp"
]);

/** Vue 2 built-in component names */
export const VUE2_BUILTIN_COMPONENT_NAMES = new Set([
  "template",
  "slot",
  "component",
  "Component",
  "transition",
  "Transition",
  "transition-group",
  "TransitionGroup",
  "keep-alive",
  "KeepAlive"
]);

/** Vue 3 built-in component names */
export const VUE3_BUILTIN_COMPONENT_NAMES = new Set([
  "template",
  "slot",
  "component",
  "Component",
  "transition",
  "Transition",
  "transition-group",
  "TransitionGroup",
  "keep-alive",
  "KeepAlive",
  "teleport",
  "Teleport",
  "suspense",
  "Suspense"
]);

/** Instance keys Vue reserves */
export const VUE_RESERVED_KEYS = new Set([
  "$data",
  "$props",
  "$el",
  "$options",
  "$parent",
  "$root",
  "$children",
  "$slots",
  "$scopedSlots",
  "$refs",
  "$isServer",
  "$attrs",
  "$listeners",
  "$watch",
  "$set",
  "$delete",
  "$on",
  "$once",
  "$off",
  "$emit",
  "$mount",
  "$forceUpdate",
  "$nextTick",
  "$destroy"
]);
