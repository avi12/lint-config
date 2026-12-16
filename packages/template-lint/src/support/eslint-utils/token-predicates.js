/** Returns a predicate matching a punctuator token with the given value */
function punctuator(value) {
  return token => token.value === value && token.type === "Punctuator";
}

/** Negates a token predicate */
function negate(predicate) {
  return token => !predicate(token);
}

export const isArrowToken = punctuator("=>");
export const isSemicolonToken = punctuator(";");
export const isOpeningParenToken = punctuator("(");
export const isClosingParenToken = punctuator(")");
export const isOpeningBracketToken = punctuator("[");
export const isClosingBracketToken = punctuator("]");
export const isOpeningBraceToken = punctuator("{");
export const isClosingBraceToken = punctuator("}");
export const isNotSemicolonToken = negate(isSemicolonToken);
export const isNotOpeningParenToken = negate(isOpeningParenToken);
export const isNotClosingParenToken = negate(isClosingParenToken);
export const isNotOpeningBraceToken = negate(isOpeningBraceToken);

/** Whether the token is a line, block or shebang comment */
export function isCommentToken(token) {
  return ["Block", "Line", "Shebang"].includes(token.type);
}
