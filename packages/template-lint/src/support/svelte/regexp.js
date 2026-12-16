const REGEXP_STRING = /^\/(.+)\/([A-Za-z]*)$/u;

/** A `/pattern/flags` string as a RegExp, anything else as an exact-match tester */
export function toRegExp(string) {
  const parts = REGEXP_STRING.exec(string);
  if (parts) {
    return new RegExp(parts[1], parts[2]);
  }

  return { test: candidate => candidate === string };
}

/** Whether a string is written as `/pattern/flags` */
export function isRegExp(string) {
  return REGEXP_STRING.test(string);
}
