import { isClosingParenToken, isOpeningParenToken } from "#template-lint/src/support/eslint-utils/token-predicates.js";
import { isNotWhitespace } from "#template-lint/src/support/svelte/indent/ast.js";
import {
  getFirstAndLastTokens,
  isBeginningOfElement,
  isBeginningOfLine
} from "#template-lint/src/support/svelte/indent/commons.js";

const PREFORMATTED_ELEMENT_NAMES = ["pre", "textarea", "template"];
/** Creates AST event handlers for svelte nodes */
export function defineVisitor(context) {
  const { sourceCode, offsets, options } = context;

  /** Offsets a quoted or mustache attribute value; returns whether it applied */
  function setWrappedValueOffsets({ node, valueStartToken, values }) {
    if (valueStartToken.type !== "Punctuator") {
      return false;
    }

    const isQuoted = ['"', "'"].includes(valueStartToken.value);
    const isMustache = !isQuoted && valueStartToken.value === "{";
    const last = sourceCode.getLastToken(node);
    const isQuoteClosed = isQuoted && last.value === valueStartToken.value;
    const isMustacheClosed = isMustache && last.value === "}";
    const isWrapped = last.type === "Punctuator" && (isQuoteClosed || isMustacheClosed);
    if (!isWrapped) {
      return false;
    }

    offsets.setOffsetToken({
      token: last,
      offset: 0,
      baseToken: valueStartToken
    });
    offsets.setOffsetElementList({
      nodes: values,
      baseNodeOrToken: valueStartToken,
      lastNodeOrToken: last,
      offset: 1
    });
    return true;
  }
  const visitor = {
    SvelteScriptElement(node) {
      offsets.setOffsetElementList({
        nodes: node.body,
        baseNodeOrToken: node.startTag,
        lastNodeOrToken: node.endTag,
        offset: options.indentScript ? 1 : 0
      });
    },
    SvelteStyleElement(node) {
      for (const child of node.children) {
        offsets.ignore(child);
      }
    },
    SvelteElement(node) {
      if (node.name.type === "Identifier" || node.name.type === "SvelteName") {
        if (PREFORMATTED_ELEMENT_NAMES.includes(node.name.name)) {
          const startTagToken = sourceCode.getFirstToken(node);
          const endTagToken = node.endTag && sourceCode.getFirstToken(node.endTag);
          offsets.setOffsetToken({
            token: endTagToken,
            offset: 0,
            baseToken: startTagToken
          });
          for (const child of node.children) {
            offsets.ignore(child);
          }
          return;
        }

        if (node.name.name === "style") {
          for (const child of node.children) {
            offsets.ignore(child);
          }
          return;
        }
      }

      if (node.endTag) {
        offsets.setOffsetElementList({
          nodes: node.children.filter(isNotEmptyTextNode),
          baseNodeOrToken: node.startTag,
          lastNodeOrToken: node.endTag,
          offset: 1
        });
      }
    },
    SvelteStartTag(node) {
      const openToken = sourceCode.getFirstToken(node);
      const closeToken = sourceCode.getLastToken(node);
      offsets.setOffsetElementList({
        nodes: node.attributes,
        baseNodeOrToken: openToken,
        lastNodeOrToken: closeToken,
        offset: 1,
        align: options.alignAttributesVertically
      });

      if (node.selfClosing) {
        const slash = sourceCode.getTokenBefore(closeToken);
        if (slash.value === "/") {
          offsets.setOffsetToken({
            token: slash,
            offset: 0,
            baseToken: openToken
          });
        }
      }
    },
    SvelteEndTag(node) {
      const openToken = sourceCode.getFirstToken(node);
      const closeToken = sourceCode.getLastToken(node);
      offsets.setOffsetElementList({
        nodes: [],
        baseNodeOrToken: openToken,
        lastNodeOrToken: closeToken,
        offset: 1
      });
    },
    SvelteAttribute(node) {
      const keyToken = sourceCode.getFirstToken(node);
      const eqToken = sourceCode.getTokenAfter(node.key);
      const hasEqToken = eqToken != null && eqToken.range[1] <= node.range[1];
      if (!hasEqToken) {
        return;
      }

      offsets.setOffsetToken({
        token: eqToken,
        offset: 1,
        baseToken: keyToken
      });
      const valueStartToken = sourceCode.getTokenAfter(eqToken);
      const hasValueStartToken = valueStartToken != null && valueStartToken.range[1] <= node.range[1];
      if (!hasValueStartToken) {
        return;
      }

      offsets.setOffsetToken({
        token: valueStartToken,
        offset: 1,
        baseToken: keyToken
      });
      const values = node.type === "SvelteAttribute" || node.type === "SvelteStyleDirective" ? node.value : [];
      if (
        setWrappedValueOffsets({
          node,
          valueStartToken,
          values
        })
      ) {
        return;
      }

      for (const value of values) {
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(value),
          offset: 0,
          baseToken: valueStartToken
        });
      }
    },
    SvelteDirective(node) {
      visitor.SvelteAttribute(node);
    },
    SvelteStyleDirective(node) {
      visitor.SvelteAttribute(node);
    },
    SvelteSpecialDirective(node) {
      visitor.SvelteAttribute(node);
    },
    SvelteShorthandAttribute(node) {
      const openToken = sourceCode.getFirstToken(node);
      const closeToken = sourceCode.getLastToken(node);
      offsets.setOffsetElementList({
        nodes: [],
        baseNodeOrToken: openToken,
        lastNodeOrToken: closeToken,
        offset: 1
      });
    },
    SvelteSpreadAttribute(node) {
      visitor.SvelteShorthandAttribute(node);
    },
    SvelteDirectiveKey(_node) {},
    SvelteSpecialDirectiveKey(_node) {},
    SvelteText(node) {
      const tokens = sourceCode.getTokens(node, {
        filter: isNotWhitespace,
        includeComments: false
      });
      const first = tokens.shift();
      if (!first) {
        return;
      }

      const isIndentedElementStart =
        !isBeginningOfLine({
          sourceCode,
          node: first
        }) && isBeginningOfElement(node);
      offsets.setOffsetToken({
        token: tokens,
        offset: Number(isIndentedElementStart),
        baseToken: first
      });
    },
    SvelteLiteral(node) {
      const tokens = sourceCode.getTokens(node, {
        filter: isNotWhitespace,
        includeComments: false
      });
      const first = tokens.shift();
      if (!first) {
        return;
      }

      offsets.setOffsetToken({
        token: tokens,
        offset: isBeginningOfLine({
          sourceCode,
          node: first
        })
          ? 0
          : 1,
        baseToken: first
      });
    },
    SvelteMustacheTag(node) {
      const openToken = sourceCode.getFirstToken(node);
      const closeToken = sourceCode.getLastToken(node);
      offsets.setOffsetElementList({
        nodes: [node.expression],
        baseNodeOrToken: openToken,
        lastNodeOrToken: closeToken,
        offset: 1
      });
    },
    SvelteDebugTag(node) {
      const openToken = sourceCode.getFirstToken(node);
      const closeToken = sourceCode.getLastToken(node);
      offsets.setOffsetElementList({
        nodes: node.identifiers,
        baseNodeOrToken: openToken,
        lastNodeOrToken: closeToken,
        offset: 1
      });
    },
    SvelteConstTag(node) {
      const openToken = sourceCode.getFirstToken(node);
      const constToken = sourceCode.getTokenAfter(openToken);
      const declarationToken = sourceCode.getFirstToken(node.declaration);
      const closeToken = sourceCode.getLastToken(node);
      offsets.setOffsetToken({
        token: constToken,
        offset: 1,
        baseToken: openToken
      });
      offsets.setOffsetToken({
        token: declarationToken,
        offset: 1,
        baseToken: openToken
      });
      offsets.setOffsetToken({
        token: closeToken,
        offset: 0,
        baseToken: openToken
      });
    },
    SvelteDeclarationTag(node) {
      const openToken = sourceCode.getFirstToken(node);
      const declarationToken = sourceCode.getFirstToken(node.declaration);
      const closeToken = sourceCode.getLastToken(node);
      offsets.setOffsetToken({
        token: declarationToken,
        offset: 1,
        baseToken: openToken
      });
      offsets.setOffsetToken({
        token: closeToken,
        offset: 0,
        baseToken: openToken
      });
    },
    SvelteRenderTag(node) {
      const openToken = sourceCode.getFirstToken(node);
      const renderToken = sourceCode.getTokenAfter(openToken);
      offsets.setOffsetToken({
        token: renderToken,
        offset: 1,
        baseToken: openToken
      });
      offsets.setOffsetToken({
        token: node.expression,
        offset: 1,
        baseToken: renderToken
      });
    },
    SvelteIfBlock(node) {
      const [openToken, ...ifTokens] = sourceCode.getFirstTokens(node, {
        count: node.elseif ? 3 : 2,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: ifTokens,
        offset: 1,
        baseToken: openToken
      });
      const exp = getFirstAndLastTokens({
        sourceCode,
        node: node.expression
      });
      offsets.setOffsetToken({
        token: exp.firstToken,
        offset: 1,
        baseToken: ifTokens[0]
      });
      const closeOpenTagToken = sourceCode.getTokenAfter(exp.lastToken);
      offsets.setOffsetToken({
        token: closeOpenTagToken,
        offset: 0,
        baseToken: openToken
      });
      for (const child of node.children) {
        const token = sourceCode.getFirstToken(child, {
          includeComments: false,
          filter: isNotWhitespace
        });
        offsets.setOffsetToken({
          token,
          offset: 1,
          baseToken: openToken
        });
      }

      if (node.else) {
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(node.else),
          offset: 0,
          baseToken: openToken
        });

        if (node.else.elseif) {
          return;
        }
      }

      const [openCloseTagToken, endIfToken, closeCloseTagToken] = sourceCode.getLastTokens(node, {
        count: 3,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: openCloseTagToken,
        offset: 0,
        baseToken: openToken
      });
      offsets.setOffsetToken({
        token: endIfToken,
        offset: 1,
        baseToken: openCloseTagToken
      });
      offsets.setOffsetToken({
        token: closeCloseTagToken,
        offset: 0,
        baseToken: openCloseTagToken
      });
    },
    SvelteElseBlock(node) {
      if (node.elseif) {
        return;
      }

      const [openToken, elseToken, closeToken] = sourceCode.getFirstTokens(node, {
        count: 3,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: elseToken,
        offset: 1,
        baseToken: openToken
      });
      offsets.setOffsetToken({
        token: closeToken,
        offset: 0,
        baseToken: openToken
      });
      for (const child of node.children) {
        const token = sourceCode.getFirstToken(child, {
          includeComments: false,
          filter: isNotWhitespace
        });
        offsets.setOffsetToken({
          token,
          offset: 1,
          baseToken: openToken
        });
      }
    },
    SvelteEachBlock(node) {
      const [openToken, eachToken] = sourceCode.getFirstTokens(node, {
        count: 2,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: eachToken,
        offset: 1,
        baseToken: openToken
      });
      offsets.setOffsetElementList({
        nodes: [node.expression, node.context, node.index],
        baseNodeOrToken: eachToken,
        lastNodeOrToken: null,
        offset: 1
      });

      if (node.key) {
        const key = getFirstAndLastTokens({
          sourceCode,
          node: node.key
        });
        offsets.setOffsetToken({
          token: key.firstToken,
          offset: 1,
          baseToken: eachToken
        });
        const closeOpenTagToken = sourceCode.getTokenAfter(key.lastToken);
        offsets.setOffsetToken({
          token: closeOpenTagToken,
          offset: 0,
          baseToken: openToken
        });
      } else {
        const closeOpenTagToken = sourceCode.getTokenAfter(node.index || node.context || node.expression);
        offsets.setOffsetToken({
          token: closeOpenTagToken,
          offset: 0,
          baseToken: openToken
        });
      }

      for (const child of node.children) {
        const token = sourceCode.getFirstToken(child, {
          includeComments: false,
          filter: isNotWhitespace
        });
        offsets.setOffsetToken({
          token,
          offset: 1,
          baseToken: openToken
        });
      }

      if (node.else) {
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(node.else),
          offset: 0,
          baseToken: openToken
        });
      }

      const [openCloseTagToken, endEachToken, closeCloseTagToken] = sourceCode.getLastTokens(node, {
        count: 3,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: openCloseTagToken,
        offset: 0,
        baseToken: openToken
      });
      offsets.setOffsetToken({
        token: endEachToken,
        offset: 1,
        baseToken: openCloseTagToken
      });
      offsets.setOffsetToken({
        token: closeCloseTagToken,
        offset: 0,
        baseToken: openCloseTagToken
      });
    },
    SvelteAwaitBlock(node) {
      const [openToken, awaitToken] = sourceCode.getFirstTokens(node, {
        count: 2,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: awaitToken,
        offset: 1,
        baseToken: openToken
      });
      const exp = getFirstAndLastTokens({
        sourceCode,
        node: node.expression
      });
      offsets.setOffsetToken({
        token: exp.firstToken,
        offset: 1,
        baseToken: awaitToken
      });

      if (node.pending) {
        const closeOpenTagToken = sourceCode.getTokenAfter(exp.lastToken);
        offsets.setOffsetToken({
          token: closeOpenTagToken,
          offset: 0,
          baseToken: openToken
        });
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(node.pending, {
            includeComments: false,
            filter: isNotWhitespace
          }),
          offset: 1,
          baseToken: openToken
        });
      }

      if (node.then) {
        if (node.kind === "await-then") {
          const thenToken = sourceCode.getTokenAfter(exp.lastToken);
          offsets.setOffsetToken({
            token: thenToken,
            offset: 1,
            baseToken: openToken
          });

          if (node.then.value) {
            offsets.setOffsetToken({
              token: sourceCode.getFirstToken(node.then.value),
              offset: 1,
              baseToken: thenToken
            });
          }

          const closeOpenTagToken = sourceCode.getTokenAfter(node.then.value || thenToken);
          offsets.setOffsetToken({
            token: closeOpenTagToken,
            offset: 0,
            baseToken: openToken
          });
        } else {
          offsets.setOffsetToken({
            token: sourceCode.getFirstToken(node.then),
            offset: 0,
            baseToken: openToken
          });
        }
      }

      if (node.catch) {
        if (node.kind === "await-catch") {
          const catchToken = sourceCode.getTokenAfter(exp.lastToken);
          offsets.setOffsetToken({
            token: catchToken,
            offset: 1,
            baseToken: openToken
          });

          if (node.catch.error) {
            offsets.setOffsetToken({
              token: sourceCode.getFirstToken(node.catch.error),
              offset: 1,
              baseToken: catchToken
            });
          }

          const closeOpenTagToken = sourceCode.getTokenAfter(node.catch.error || catchToken);
          offsets.setOffsetToken({
            token: closeOpenTagToken,
            offset: 0,
            baseToken: openToken
          });
        } else {
          offsets.setOffsetToken({
            token: sourceCode.getFirstToken(node.catch),
            offset: 0,
            baseToken: openToken
          });
        }
      }

      const [openCloseTagToken, endAwaitToken, closeCloseTagToken] = sourceCode.getLastTokens(node, {
        count: 3,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: openCloseTagToken,
        offset: 0,
        baseToken: openToken
      });
      offsets.setOffsetToken({
        token: endAwaitToken,
        offset: 1,
        baseToken: openCloseTagToken
      });
      offsets.setOffsetToken({
        token: closeCloseTagToken,
        offset: 0,
        baseToken: openCloseTagToken
      });
    },
    SvelteAwaitPendingBlock(node) {
      const openToken = sourceCode.getFirstToken(node);
      for (const child of node.children) {
        const token = sourceCode.getFirstToken(child, {
          includeComments: false,
          filter: isNotWhitespace
        });
        offsets.setOffsetToken({
          token,
          offset: 1,
          baseToken: openToken
        });
      }
    },
    SvelteAwaitThenBlock(node) {
      if (!node.awaitThen) {
        const [openToken, thenToken] = sourceCode.getFirstTokens(node, {
          count: 2,
          includeComments: false
        });
        offsets.setOffsetToken({
          token: thenToken,
          offset: 1,
          baseToken: openToken
        });

        if (node.value) {
          const valueToken = sourceCode.getFirstToken(node.value);
          offsets.setOffsetToken({
            token: valueToken,
            offset: 1,
            baseToken: thenToken
          });
        }

        const closeOpenTagToken = sourceCode.getTokenAfter(node.value || thenToken);
        offsets.setOffsetToken({
          token: closeOpenTagToken,
          offset: 0,
          baseToken: openToken
        });
      }

      const openToken = sourceCode.getFirstToken(node);
      for (const child of node.children) {
        const token = sourceCode.getFirstToken(child, {
          includeComments: false,
          filter: isNotWhitespace
        });
        offsets.setOffsetToken({
          token,
          offset: 1,
          baseToken: openToken
        });
      }
    },
    SvelteAwaitCatchBlock(node) {
      if (!node.awaitCatch) {
        const [openToken, catchToken] = sourceCode.getFirstTokens(node, {
          count: 2,
          includeComments: false
        });
        offsets.setOffsetToken({
          token: catchToken,
          offset: 1,
          baseToken: openToken
        });

        if (node.error) {
          const errorToken = sourceCode.getFirstToken(node.error);
          offsets.setOffsetToken({
            token: errorToken,
            offset: 1,
            baseToken: catchToken
          });
        }

        const closeOpenTagToken = sourceCode.getTokenAfter(node.error || catchToken);
        offsets.setOffsetToken({
          token: closeOpenTagToken,
          offset: 0,
          baseToken: openToken
        });
      }

      const openToken = sourceCode.getFirstToken(node);
      for (const child of node.children) {
        const token = sourceCode.getFirstToken(child, {
          includeComments: false,
          filter: isNotWhitespace
        });
        offsets.setOffsetToken({
          token,
          offset: 1,
          baseToken: openToken
        });
      }
    },
    SvelteKeyBlock(node) {
      const [openToken, keyToken] = sourceCode.getFirstTokens(node, {
        count: 2,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: keyToken,
        offset: 1,
        baseToken: openToken
      });
      const exp = getFirstAndLastTokens({
        sourceCode,
        node: node.expression
      });
      offsets.setOffsetToken({
        token: exp.firstToken,
        offset: 1,
        baseToken: keyToken
      });
      const closeOpenTagToken = sourceCode.getTokenAfter(exp.lastToken);
      offsets.setOffsetToken({
        token: closeOpenTagToken,
        offset: 0,
        baseToken: openToken
      });
      for (const child of node.children) {
        const token = sourceCode.getFirstToken(child, {
          includeComments: false,
          filter: isNotWhitespace
        });
        offsets.setOffsetToken({
          token,
          offset: 1,
          baseToken: openToken
        });
      }
      const [openCloseTagToken, endKeyToken, closeCloseTagToken] = sourceCode.getLastTokens(node, {
        count: 3,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: openCloseTagToken,
        offset: 0,
        baseToken: openToken
      });
      offsets.setOffsetToken({
        token: endKeyToken,
        offset: 1,
        baseToken: openCloseTagToken
      });
      offsets.setOffsetToken({
        token: closeCloseTagToken,
        offset: 0,
        baseToken: openCloseTagToken
      });
    },
    SvelteSnippetBlock(node) {
      const [openToken, snippetToken] = sourceCode.getFirstTokens(node, {
        count: 2,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: snippetToken,
        offset: 1,
        baseToken: openToken
      });
      const snippetName = sourceCode.getTokenAfter(snippetToken);
      offsets.setOffsetToken({
        token: snippetName,
        offset: 1,
        baseToken: snippetToken
      });
      const leftParenToken = sourceCode.getTokenBefore(node.params[0] || sourceCode.getLastToken(node), {
        filter: isOpeningParenToken,
        includeComments: false
      });
      const rightParenToken = sourceCode.getTokenAfter(node.params[node.params.length - 1] || leftParenToken, {
        filter: isClosingParenToken,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: leftParenToken,
        offset: 1,
        baseToken: snippetName
      });
      offsets.setOffsetElementList({
        nodes: node.params,
        baseNodeOrToken: leftParenToken,
        lastNodeOrToken: rightParenToken,
        offset: 1
      });
      const closeOpenTagToken = sourceCode.getTokenAfter(rightParenToken);
      offsets.setOffsetToken({
        token: closeOpenTagToken,
        offset: 0,
        baseToken: openToken
      });
      for (const child of node.children) {
        const token = sourceCode.getFirstToken(child, {
          includeComments: false,
          filter: isNotWhitespace
        });
        offsets.setOffsetToken({
          token,
          offset: 1,
          baseToken: openToken
        });
      }
      const [openCloseTagToken, endSnippetToken, closeCloseTagToken] = sourceCode.getLastTokens(node, {
        count: 3,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: openCloseTagToken,
        offset: 0,
        baseToken: openToken
      });
      offsets.setOffsetToken({
        token: endSnippetToken,
        offset: 1,
        baseToken: openCloseTagToken
      });
      offsets.setOffsetToken({
        token: closeCloseTagToken,
        offset: 0,
        baseToken: openCloseTagToken
      });
    },
    SvelteHTMLComment(_node) {},
    SvelteName(_node) {},
    SvelteMemberExpressionName(_node) {}
  };
  return visitor;
}
/** Check whether the given node is not an empty text node */
function isNotEmptyTextNode(node) {
  return !(node.type === "SvelteText" && node.value.trim() === "");
}
