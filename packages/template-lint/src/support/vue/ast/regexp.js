const REGEXP_CHARACTER = /[\^$.*+?()[\]{}|]/gu;
const HAS_REGEXP_CHARACTER = new RegExp(REGEXP_CHARACTER.source, "u");
const REGEXP_STRING = /^\/(.+)\/(.*)$/u;

/** Escapes the RegExp special characters of a string */
export function escape(text) {
  return text && HAS_REGEXP_CHARACTER.test(text) ? text.replaceAll(REGEXP_CHARACTER, String.raw`\$&`) : text;
}

/** `"/x/i"` becomes `/x/i`; any other string becomes an exact, escaped match. `flags.add`/`flags.remove` force flags */
export function toRegExp({ text, flags = {} }) {
  const parts = REGEXP_STRING.exec(text);
  const { add = "", remove = "" } = typeof flags === "object" ? flags : {};
  if (!parts) {
    return new RegExp(`^${escape(text)}$`, add);
  }

  return new RegExp(parts[1], parts[2].replaceAll(new RegExp(`[${add}${remove}]`, "gu"), "") + add);
}

/** Whether a string is written as `/regexp/flags` */
export function isRegExp(text) {
  return REGEXP_STRING.test(text);
}

/** One predicate matching any of the given strings against any pattern (plain or `/regexp/flags`) */
export function toRegExpGroupMatcher(patterns = []) {
  if (patterns.length === 0) {
    return () => false;
  }

  const regexps = patterns.map(pattern =>
    toRegExp({
      text: pattern,
      flags: {
        remove: "g"
      }
    })
  );
  return (...candidates) => regexps.some(regexp => candidates.some(candidate => regexp.test(candidate)));
}
