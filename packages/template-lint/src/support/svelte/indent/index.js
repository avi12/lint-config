import {
  isClosingBraceToken,
  isClosingBracketToken,
  isClosingParenToken,
  isCommentToken
} from "#template-lint/src/support/eslint-utils/token-predicates.js";
import { isNotWhitespace } from "#template-lint/src/support/svelte/indent/ast.js";
import * as esVisitors from "#template-lint/src/support/svelte/indent/es.js";
import { OffsetContext } from "#template-lint/src/support/svelte/indent/offset-context.js";
import * as svVisitors from "#template-lint/src/support/svelte/indent/svelte.js";
import * as tsVisitors from "#template-lint/src/support/svelte/indent/ts.js";

/** Normalize options */
function parseOptions({ options, defaultOptions }) {
  const ret = {
    indentChar: " ",
    indentScript: true,
    indentSize: 2,
    switchCase: 1,
    alignAttributesVertically: false,
    ignoredNodes: [],
    ...defaultOptions
  };
  if (Number.isSafeInteger(options.indent)) {
    ret.indentSize = Number(options.indent);
  } else if (options.indent === "tab") {
    ret.indentChar = "\t";
    ret.indentSize = 1;
  }

  if (typeof options.indentScript === "boolean") {
    ret.indentScript = options.indentScript;
  }

  const hasSwitchCase = options.switchCase != null && Number.isSafeInteger(options.switchCase);
  if (hasSwitchCase) {
    ret.switchCase = options.switchCase;
  }

  if (options.ignoredNodes != null) {
    ret.ignoredNodes = options.ignoredNodes;
  }

  if (options.alignAttributesVertically && ret.indentChar === " ") {
    ret.alignAttributesVertically = true;
  } else if (ret.indentChar !== " ") {
    ret.alignAttributesVertically = false;
  }

  return ret;
}
/** Creates AST event handlers for html-indent */
export function defineVisitor({ context, defaultOptions }) {
  if (!context.filename.endsWith(".svelte")) {
    return {};
  }

  const options = parseOptions({
    options: context.options[0] || {},
    defaultOptions
  });
  const sourceCode = context.sourceCode;
  const offsets = new OffsetContext({
    sourceCode,
    options
  });
  /** Get the text of the indentation part of the given location */
  function getIndentText({ line, column }) {
    return sourceCode.lines[line - 1].slice(0, column);
  }
  /** Validate the given token with the pre-calculated expected indentation */
  function validateToken({ token, expectedIndent, optionalExpectedIndents }) {
    const line = token.loc.start.line;
    const indentText = getIndentText(token.loc.start);
    if (indentText.trim() !== "") {
      return;
    }

    const actualIndent = token.loc.start.column;
    const mismatchCharIndexes = [];
    for (let i = 0; i < indentText.length; ++i) {
      if (indentText[i] !== options.indentChar) {
        mismatchCharIndexes.push(i);
      }
    }

    const isUnexpectedIndent = actualIndent !== expectedIndent && !optionalExpectedIndents?.includes(actualIndent);
    const indentUnit = options.indentChar === "\t" ? "tab" : "space";
    if (isUnexpectedIndent) {
      const loc = {
        start: {
          line,
          column: 0
        },
        end: {
          line,
          column: actualIndent
        }
      };
      context.report({
        loc,
        messageId: "unexpectedIndentation",
        data: {
          expectedIndent: String(expectedIndent),
          actualIndent: String(actualIndent),
          expectedUnit: indentUnit,
          actualUnit: mismatchCharIndexes.length ? "whitespace" : indentUnit,
          expectedIndentPlural: expectedIndent === 1 ? "" : "s",
          actualIndentPlural: actualIndent === 1 ? "" : "s"
        },
        fix(fixer) {
          return fixer.replaceTextRange(
            [sourceCode.getIndexFromLoc(loc.start), sourceCode.getIndexFromLoc(loc.end)],
            options.indentChar.repeat(expectedIndent)
          );
        }
      });
      return;
    }

    for (const i of mismatchCharIndexes) {
      const loc = {
        start: {
          line,
          column: i
        },
        end: {
          line,
          column: i + 1
        }
      };
      context.report({
        loc,
        messageId: "unexpectedChar",
        data: {
          expected: JSON.stringify(options.indentChar),
          actual: JSON.stringify(indentText[i])
        },
        fix(fixer) {
          return fixer.replaceTextRange(
            [sourceCode.getIndexFromLoc(loc.start), sourceCode.getIndexFromLoc(loc.end)],
            options.indentChar
          );
        }
      });
    }
  }
  /** Get the expected indents of the comments before the given next token */
  function getCommentExpectedIndents({ nextToken, nextExpectedIndent, lastExpectedIndent }) {
    const isClosingToken =
      isClosingParenToken(nextToken) || isClosingBraceToken(nextToken) || isClosingBracketToken(nextToken);
    const isBeforeClosingToken = lastExpectedIndent != null && isClosingToken;
    if (isBeforeClosingToken) {
      if (nextExpectedIndent === lastExpectedIndent) {
        return [nextExpectedIndent + options.indentSize, nextExpectedIndent];
      }

      return [lastExpectedIndent, nextExpectedIndent];
    }

    return [nextExpectedIndent];
  }
  /** Process line tokens */
  function processLine({ tokens, prevComments, prevToken, prevExpectedIndent, calculator }) {
    const firstToken = tokens[0];
    const actualIndent = firstToken.loc.start.column;
    const expectedIndent = calculator.getExpectedIndentFromTokens(tokens);
    if (expectedIndent == null) {
      calculator.saveExpectedIndent({
        tokens,
        expectedIndent: actualIndent
      });
      return null;
    }

    const lineExpectedIndent = Math.min(
      ...tokens.map(tok => calculator.getExpectedIndentFromToken(tok)).filter(indent => indent != null)
    );
    calculator.saveExpectedIndent({
      tokens,
      expectedIndent: lineExpectedIndent
    });
    let prev = prevToken;
    if (prevComments.length) {
      if (prev && prev.loc.end.line < prevComments[0].loc.start.line) {
        const [commentExpectedIndent, ...commentOptionalExpectedIndents] = getCommentExpectedIndents({
          nextToken: firstToken,
          nextExpectedIndent: expectedIndent,
          lastExpectedIndent: prevExpectedIndent
        });
        validateToken({
          token: prevComments[0],
          expectedIndent: commentExpectedIndent,
          optionalExpectedIndents: commentOptionalExpectedIndents
        });
      }

      prev = prevComments[prevComments.length - 1];
    }

    if (prev && prev.loc.end.line < tokens[0].loc.start.line) {
      validateToken({
        token: tokens[0],
        expectedIndent
      });
    }

    return lineExpectedIndent;
  }
  const indentContext = {
    sourceCode,
    options,
    offsets
  };
  const nodesVisitor = {
    ...esVisitors.defineVisitor(indentContext),
    ...svVisitors.defineVisitor(indentContext),
    ...tsVisitors.defineVisitor(indentContext)
  };
  const knownNodes = new Set(Object.keys(nodesVisitor));
  /** Build a visitor combined with a visitor to handle the given ignore selector */
  function compositingIgnoresVisitor(visitor) {
    for (const ignoreSelector of options.ignoredNodes) {
      const key = `${ignoreSelector}:exit`;
      if (visitor[key]) {
        const handler = visitor[key];
        visitor[key] = function (node, ...args) {
          const ret = handler.call(this, node, ...args);
          offsets.ignore(node);
          return ret;
        };
      } else {
        visitor[key] = node => offsets.ignore(node);
      }
    }
    return visitor;
  }
  return compositingIgnoresVisitor({
    ...nodesVisitor,
    "*:exit"(node) {
      if (!knownNodes.has(node.type)) {
        offsets.ignore(node);
      }
    },
    "Program:exit"(node) {
      const calculator = offsets.getOffsetCalculator();
      let prevToken = null;
      let prevExpectedIndent = null;
      for (const { prevComments, tokens } of iterateLineTokens()) {
        prevExpectedIndent = processLine({
          tokens,
          prevComments,
          prevToken,
          prevExpectedIndent,
          calculator
        });
        prevToken = tokens[tokens.length - 1];
      }
      /**
       * Iterate line tokens
       * @yields {{ prevComments: object[], tokens: object[] }} The tokens of each line with the comment lines before it
       */
      function* iterateLineTokens() {
        let line = 0;
        let prevComments = [];
        let bufferTokens = [];
        for (const token of sourceCode.getTokens(node, {
          includeComments: true,
          filter: isNotWhitespace
        })) {
          const thisLine = token.loc.start.line;
          const isSameLine = line === thisLine || bufferTokens.length === 0;
          if (isSameLine) {
            bufferTokens.push(token);
          } else {
            if (isCommentToken(bufferTokens[0]) && bufferTokens.every(isCommentToken)) {
              prevComments.push(bufferTokens[0]);
            } else {
              yield {
                prevComments,
                tokens: bufferTokens
              };
              prevComments = [];
            }

            bufferTokens = [token];
          }

          line = thisLine;
        }

        if (bufferTokens.length && !bufferTokens.every(isCommentToken)) {
          yield {
            prevComments,
            tokens: bufferTokens
          };
        }
      }
    }
  });
}
