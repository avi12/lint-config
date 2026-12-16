const SYMBOLS = /[!"#%&'()*+,./:;<=>?@[\\\]^`{|}]/u;
const UPPER = /[A-Z]/u;

/** Uppercases the first character */
export function capitalize(text) {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

function hasSymbols(text) {
  return SYMBOLS.test(text);
}

function hasUpper(text) {
  return UPPER.test(text);
}

/** Converts text to kebab-case */
export function kebabCase(text) {
  return text
    .replaceAll("_", "-")
    .replaceAll(/\B([A-Z])/gu, "-$1")
    .toLowerCase();
}

/** Whether text is kebab-case */
export function isKebabCase(text) {
  return !hasUpper(text) && !hasSymbols(text) && !text.startsWith("-") && !/_|--|\s/u.test(text);
}

/** Converts text to snake_case */
export function snakeCase(text) {
  return text
    .replaceAll(/\B([A-Z])/gu, "_$1")
    .replaceAll("-", "_")
    .toLowerCase();
}

/** Whether text is snake_case */
export function isSnakeCase(text) {
  return !hasUpper(text) && !hasSymbols(text) && !/-|__|\s/u.test(text);
}

/** Whether text is PascalCase */
export function isPascalCase(text) {
  return !hasSymbols(text) && !/^[a-z]/u.test(text) && !/-|_|\s/u.test(text);
}

/** Converts text to camelCase */
export function camelCase(text) {
  if (isPascalCase(text)) {
    return text.charAt(0).toLowerCase() + text.slice(1);
  }

  return text.replaceAll(/[-_](\w)/gu, (_match, character) => (character ? character.toUpperCase() : ""));
}

/** Whether text is camelCase */
export function isCamelCase(text) {
  return !hasSymbols(text) && !/^[A-Z]/u.test(text) && !/-|_|\s/u.test(text);
}

/** Converts text to PascalCase */
export function pascalCase(text) {
  return capitalize(camelCase(text));
}

const CONVERTERS = {
  "kebab-case": kebabCase,
  snake_case: snakeCase,
  camelCase,
  PascalCase: pascalCase
};

const CHECKERS = {
  "kebab-case": isKebabCase,
  snake_case: isSnakeCase,
  camelCase: isCamelCase,
  PascalCase: isPascalCase
};

/** The checker for a casing name, PascalCase by default */
export function getChecker(name) {
  return CHECKERS[name] ?? isPascalCase;
}

/** The converter for a casing name, PascalCase by default */
export function getConverter(name) {
  return CONVERTERS[name] ?? pascalCase;
}

/** A converter that keeps the original text when the result still fails the casing check */
export function getExactConverter(name) {
  const converter = getConverter(name);
  const checker = getChecker(name);
  return text => {
    const result = converter(text);
    return checker(result) ? result : text;
  };
}

/** The casings eslint-plugin-vue rules accept by default */
export const ALLOWED_CASE_OPTIONS = ["camelCase", "kebab-case", "PascalCase"];
