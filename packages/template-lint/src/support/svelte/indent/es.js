import {
  isArrowToken,
  isClosingBraceToken,
  isClosingBracketToken,
  isClosingParenToken,
  isNotClosingParenToken,
  isNotOpeningParenToken,
  isNotSemicolonToken,
  isOpeningBraceToken,
  isOpeningBracketToken,
  isOpeningParenToken,
  isSemicolonToken
} from "#template-lint/src/support/eslint-utils/token-predicates.js";
import { getFirstAndLastTokens } from "#template-lint/src/support/svelte/indent/commons.js";

/** Creates AST event handlers for ES nodes */
export function defineVisitor(context) {
  const { sourceCode, offsets, options } = context;
  /** Offset the import attributes after an export source */
  function setAssertionOffsets({ assertionTokens, lastToken, exportToken }) {
    const assertToken = assertionTokens.shift();
    if (!assertToken) {
      return;
    }

    offsets.setOffsetToken({
      token: assertToken,
      offset: 0,
      baseToken: exportToken
    });
    const assertionOpen = assertionTokens.shift();
    if (!assertionOpen) {
      return;
    }

    offsets.setOffsetToken({
      token: assertionOpen,
      offset: 1,
      baseToken: assertToken
    });
    offsets.setOffsetElementList({
      nodes: assertionTokens,
      baseNodeOrToken: assertionOpen,
      lastNodeOrToken: lastToken,
      offset: 1
    });
  }
  /** Find the head of chaining nodes */
  function getChainHeadNode(node) {
    let target = node;
    let parent = target.parent;
    while (
      parent &&
      (parent.type === "AssignmentExpression" ||
        parent.type === "AssignmentPattern" ||
        parent.type === "BinaryExpression" ||
        parent.type === "LogicalExpression")
    ) {
      const prevToken = sourceCode.getTokenBefore(target);
      const nextToken = sourceCode.getTokenAfter(target);
      if (prevToken && isOpeningParenToken(prevToken) && nextToken && isClosingParenToken(nextToken)) {
        break;
      }

      target = parent;
      parent = target.parent;
    }
    return target;
  }
  const visitor = {
    Program(node) {
      for (const body of node.body) {
        if (body.type === "SvelteText" && !body.value.trim()) {
          continue;
        }

        offsets.setStartOffsetToken({
          token: sourceCode.getFirstToken(body),
          offset: 0
        });
      }
    },
    ArrayExpression(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const rightToken = sourceCode.getTokenAfter(node.elements[node.elements.length - 1] || firstToken, {
        filter: isClosingBracketToken,
        includeComments: false
      });
      offsets.setOffsetElementList({
        nodes: node.elements,
        baseNodeOrToken: firstToken,
        lastNodeOrToken: rightToken,
        offset: 1
      });
    },
    ArrayPattern(node) {
      visitor.ArrayExpression(node);
    },
    ArrowFunctionExpression(node) {
      const [firstToken, secondToken] = sourceCode.getFirstTokens(node, {
        count: 2,
        includeComments: false
      });
      const leftToken = node.async ? secondToken : firstToken;
      const arrowToken = sourceCode.getTokenBefore(node.body, {
        filter: isArrowToken,
        includeComments: false
      });
      if (node.async) {
        offsets.setOffsetToken({
          token: secondToken,
          offset: 1,
          baseToken: firstToken
        });
      }

      if (isOpeningParenToken(leftToken)) {
        const rightToken = sourceCode.getTokenAfter(node.params[node.params.length - 1] || leftToken, {
          filter: isClosingParenToken,
          includeComments: false
        });
        offsets.setOffsetElementList({
          nodes: node.params,
          baseNodeOrToken: leftToken,
          lastNodeOrToken: rightToken,
          offset: 1
        });
      }

      offsets.setOffsetToken({
        token: arrowToken,
        offset: 1,
        baseToken: firstToken
      });
      const bodyFirstToken = sourceCode.getFirstToken(node.body);
      offsets.setOffsetToken({
        token: bodyFirstToken,
        offset: isOpeningBraceToken(bodyFirstToken) ? 0 : 1,
        baseToken: firstToken
      });
    },
    AssignmentExpression(node) {
      const baseNode = getChainHeadNode(node);
      const opToken = sourceCode.getTokenAfter(node.left, {
        filter: isNotClosingParenToken,
        includeComments: false
      });
      const baseToken =
        baseNode.type === "AssignmentExpression" || baseNode.type === "AssignmentPattern"
          ? sourceCode.getFirstToken(baseNode)
          : getFirstAndLastTokens({
              sourceCode,
              node: baseNode
            }).firstToken;
      const leftToken = getFirstAndLastTokens({
        sourceCode,
        node: node.left
      }).firstToken;
      const rightToken = getFirstAndLastTokens({
        sourceCode,
        node: node.right
      }).firstToken;
      offsets.setOffsetToken({
        token: [leftToken === baseToken ? null : leftToken, opToken, rightToken],
        offset: 1,
        baseToken
      });
    },
    AssignmentPattern(node) {
      visitor.AssignmentExpression(node);
    },
    BinaryExpression(node) {
      visitor.AssignmentExpression(node);
    },
    LogicalExpression(node) {
      visitor.AssignmentExpression(node);
    },
    AwaitExpression(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const nextToken = sourceCode.getTokenAfter(firstToken);
      offsets.setOffsetToken({
        token: nextToken,
        offset: 1,
        baseToken: firstToken
      });
    },
    RestElement(node) {
      visitor.AwaitExpression(node);
    },
    SpreadElement(node) {
      visitor.AwaitExpression(node);
    },
    UnaryExpression(node) {
      visitor.AwaitExpression(node);
    },
    BlockStatement(node) {
      offsets.setOffsetElementList({
        nodes: node.body,
        baseNodeOrToken: sourceCode.getFirstToken(node),
        lastNodeOrToken: sourceCode.getLastToken(node),
        offset: 1
      });
    },
    ClassBody(node) {
      visitor.BlockStatement(node);
    },
    BreakStatement(node) {
      if (node.label) {
        const firstToken = sourceCode.getFirstToken(node);
        const nextToken = sourceCode.getTokenAfter(firstToken);
        offsets.setOffsetToken({
          token: nextToken,
          offset: 1,
          baseToken: firstToken
        });
      }
    },
    ContinueStatement(node) {
      visitor.BreakStatement(node);
    },
    CallExpression(node) {
      const typeArguments = node.typeArguments ?? node.typeParameters;
      const firstToken = sourceCode.getFirstToken(node);
      const leftParenToken = sourceCode.getTokenAfter(typeArguments || node.callee, {
        filter: isOpeningParenToken,
        includeComments: false
      });
      const rightParenToken = sourceCode.getLastToken(node);
      if (typeArguments) {
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(typeArguments),
          offset: 1,
          baseToken: firstToken
        });
      }

      for (const optionalToken of sourceCode.getTokensBetween(
        sourceCode.getLastToken(typeArguments || node.callee),
        leftParenToken,
        {
          filter: isOptionalToken,
          includeComments: false
        }
      )) {
        offsets.setOffsetToken({
          token: optionalToken,
          offset: 1,
          baseToken: firstToken
        });
      }
      offsets.setOffsetToken({
        token: leftParenToken,
        offset: 1,
        baseToken: firstToken
      });
      offsets.setOffsetElementList({
        nodes: node.arguments,
        baseNodeOrToken: leftParenToken,
        lastNodeOrToken: rightParenToken,
        offset: 1
      });
    },
    CatchClause(node) {
      const catchToken = sourceCode.getFirstToken(node);
      if (node.param != null) {
        const leftParenToken = sourceCode.getTokenBefore(node.param);
        const rightParenToken = sourceCode.getTokenAfter(node.param);
        offsets.setOffsetToken({
          token: leftParenToken,
          offset: 1,
          baseToken: catchToken
        });
        offsets.setOffsetElementList({
          nodes: [node.param],
          baseNodeOrToken: leftParenToken,
          lastNodeOrToken: rightParenToken,
          offset: 1
        });
      }

      const bodyToken = sourceCode.getFirstToken(node.body);
      offsets.setOffsetToken({
        token: bodyToken,
        offset: 0,
        baseToken: catchToken
      });
    },
    ClassDeclaration(node) {
      const classToken = sourceCode.getFirstToken(node);
      if (node.id != null) {
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(node.id),
          offset: 1,
          baseToken: classToken
        });
      }

      if (node.superClass != null) {
        const extendsToken = sourceCode.getTokenBefore(node.superClass);
        const superClassToken = sourceCode.getTokenAfter(extendsToken);
        offsets.setOffsetToken({
          token: extendsToken,
          offset: 1,
          baseToken: classToken
        });
        offsets.setOffsetToken({
          token: superClassToken,
          offset: 1,
          baseToken: extendsToken
        });
      }

      const bodyToken = sourceCode.getFirstToken(node.body);
      offsets.setOffsetToken({
        token: bodyToken,
        offset: 0,
        baseToken: classToken
      });
    },
    ClassExpression(node) {
      visitor.ClassDeclaration(node);
    },
    ConditionalExpression(node) {
      const questionToken = sourceCode.getTokenAfter(node.test, {
        filter: isNotClosingParenToken,
        includeComments: false
      });
      const consequentToken = sourceCode.getTokenAfter(questionToken);
      const colonToken = sourceCode.getTokenAfter(node.consequent, {
        filter: isNotClosingParenToken,
        includeComments: false
      });
      const alternateToken = sourceCode.getTokenAfter(colonToken);
      let baseNode = node;
      let parent = baseNode.parent;
      while (parent && parent.type === "ConditionalExpression" && parent.alternate === baseNode) {
        baseNode = parent;
        parent = baseNode.parent;
      }
      const baseToken = sourceCode.getFirstToken(baseNode);
      offsets.setOffsetToken({
        token: [questionToken, colonToken],
        offset: 1,
        baseToken
      });
      offsets.setOffsetToken({
        token: consequentToken,
        offset: 1,
        baseToken: questionToken
      });
      offsets.setOffsetToken({
        token: alternateToken,
        offset: 1,
        baseToken: colonToken
      });
    },
    DoWhileStatement(node) {
      const doToken = sourceCode.getFirstToken(node);
      const whileToken = sourceCode.getTokenAfter(node.body, {
        filter: isNotClosingParenToken,
        includeComments: false
      });
      const leftParenToken = sourceCode.getTokenAfter(whileToken);
      const rightParenToken = sourceCode.getTokenAfter(node.test);
      const bodyFirstToken = sourceCode.getFirstToken(node.body);
      offsets.setOffsetToken({
        token: bodyFirstToken,
        offset: isOpeningBraceToken(bodyFirstToken) ? 0 : 1,
        baseToken: doToken
      });
      offsets.setOffsetToken({
        token: whileToken,
        offset: 0,
        baseToken: doToken
      });
      offsets.setOffsetToken({
        token: leftParenToken,
        offset: 1,
        baseToken: whileToken
      });
      offsets.setOffsetElementList({
        nodes: [node.test],
        baseNodeOrToken: leftParenToken,
        lastNodeOrToken: rightParenToken,
        offset: 1
      });
    },
    ExportAllDeclaration(node) {
      const exportToken = sourceCode.getFirstToken(node);
      const tokens = sourceCode.getTokensBetween(exportToken, node.source);
      const fromIndex = tokens.findIndex(tok => tok.value === "from");
      const fromToken = tokens[fromIndex];
      const beforeTokens = tokens.slice(0, fromIndex);
      const afterTokens = [...tokens.slice(fromIndex + 1), sourceCode.getFirstToken(node.source)];
      if (!node.exported) {
        offsets.setOffsetToken({
          token: beforeTokens,
          offset: 1,
          baseToken: exportToken
        });
      } else {
        const asIndex = beforeTokens.findIndex(tok => tok.value === "as");
        offsets.setOffsetToken({
          token: beforeTokens.slice(0, asIndex),
          offset: 1,
          baseToken: exportToken
        });
        offsets.setOffsetToken({
          token: beforeTokens.slice(asIndex),
          offset: 1,
          baseToken: beforeTokens[asIndex - 1]
        });
      }

      offsets.setOffsetToken({
        token: fromToken,
        offset: 0,
        baseToken: exportToken
      });
      offsets.setOffsetToken({
        token: afterTokens,
        offset: 1,
        baseToken: fromToken
      });
      const lastToken = sourceCode.getLastToken(node, {
        filter: isNotSemicolonToken,
        includeComments: false
      });
      const assertionTokens = sourceCode.getTokensBetween(node.source, lastToken);
      if (assertionTokens.length) {
        const assertToken = assertionTokens.shift();
        offsets.setOffsetToken({
          token: assertToken,
          offset: 0,
          baseToken: exportToken
        });
        const assertionOpen = assertionTokens.shift();
        if (assertionOpen) {
          offsets.setOffsetToken({
            token: assertionOpen,
            offset: 1,
            baseToken: assertToken
          });
          offsets.setOffsetElementList({
            nodes: assertionTokens,
            baseNodeOrToken: assertionOpen,
            lastNodeOrToken: lastToken,
            offset: 1
          });
        }
      }
    },
    ExportDefaultDeclaration(node) {
      const exportToken = sourceCode.getFirstToken(node);
      const declarationToken = getFirstAndLastTokens({
        sourceCode,
        node: node.declaration
      }).firstToken;
      const defaultTokens = sourceCode.getTokensBetween(exportToken, declarationToken);
      offsets.setOffsetToken({
        token: [...defaultTokens, declarationToken],
        offset: 1,
        baseToken: exportToken
      });
    },
    ExportNamedDeclaration(node) {
      const exportToken = sourceCode.getFirstToken(node);
      if (node.declaration) {
        const declarationToken = sourceCode.getFirstToken(node.declaration);
        offsets.setOffsetToken({
          token: declarationToken,
          offset: 1,
          baseToken: exportToken
        });
      } else {
        const firstSpecifier = node.specifiers[0];
        if (!firstSpecifier || firstSpecifier.type === "ExportSpecifier") {
          const leftBraceTokens = firstSpecifier
            ? sourceCode.getTokensBetween(exportToken, firstSpecifier)
            : [sourceCode.getTokenAfter(exportToken)];
          const rightBraceToken = node.source
            ? sourceCode.getTokenBefore(node.source, {
                filter: isClosingBraceToken,
                includeComments: false
              })
            : sourceCode.getLastToken(node, {
                filter: isClosingBraceToken,
                includeComments: false
              });
          offsets.setOffsetToken({
            token: leftBraceTokens,
            offset: 0,
            baseToken: exportToken
          });
          offsets.setOffsetElementList({
            nodes: node.specifiers,
            baseNodeOrToken: leftBraceTokens[leftBraceTokens.length - 1],
            lastNodeOrToken: rightBraceToken,
            offset: 1
          });

          if (node.source) {
            const [fromToken, ...tokens] = sourceCode.getTokensBetween(rightBraceToken, node.source);
            offsets.setOffsetToken({
              token: fromToken,
              offset: 0,
              baseToken: exportToken
            });
            offsets.setOffsetToken({
              token: [...tokens, sourceCode.getFirstToken(node.source)],
              offset: 1,
              baseToken: fromToken
            });
            const lastToken = sourceCode.getLastToken(node, {
              filter: isNotSemicolonToken,
              includeComments: false
            });
            setAssertionOffsets({
              assertionTokens: sourceCode.getTokensBetween(node.source, lastToken),
              lastToken,
              exportToken
            });
          }
        } else {
        }
      }
    },
    ExportSpecifier(node) {
      const tokens = sourceCode.getTokens(node);
      let firstToken = tokens.shift();
      if (firstToken.value === "type") {
        const typeToken = firstToken;
        firstToken = tokens.shift();
        offsets.setOffsetToken({
          token: firstToken,
          offset: 0,
          baseToken: typeToken
        });
      }

      offsets.setOffsetToken({
        token: tokens,
        offset: 1,
        baseToken: firstToken
      });
    },
    ForInStatement(node) {
      const forToken = sourceCode.getFirstToken(node);
      const awaitToken = (node.type === "ForOfStatement" && node.await && sourceCode.getTokenAfter(forToken)) || null;
      const leftParenToken = sourceCode.getTokenAfter(awaitToken || forToken);
      const leftToken = sourceCode.getFirstToken(node.left);
      const inOrOfToken = sourceCode.getTokenAfter(node.left, {
        filter: isNotClosingParenToken,
        includeComments: false
      });
      const rightToken = sourceCode.getTokenAfter(inOrOfToken);
      const rightParenToken = sourceCode.getTokenBefore(node.body, {
        filter: isNotOpeningParenToken,
        includeComments: false
      });
      if (awaitToken != null) {
        offsets.setOffsetToken({
          token: awaitToken,
          offset: 0,
          baseToken: forToken
        });
      }

      offsets.setOffsetToken({
        token: leftParenToken,
        offset: 1,
        baseToken: forToken
      });
      offsets.setOffsetToken({
        token: leftToken,
        offset: 1,
        baseToken: leftParenToken
      });
      offsets.setOffsetToken({
        token: [inOrOfToken, rightToken],
        offset: 1,
        baseToken: leftToken
      });
      offsets.setOffsetToken({
        token: rightParenToken,
        offset: 0,
        baseToken: leftParenToken
      });
      const bodyFirstToken = sourceCode.getFirstToken(node.body);
      offsets.setOffsetToken({
        token: bodyFirstToken,
        offset: isOpeningBraceToken(bodyFirstToken) ? 0 : 1,
        baseToken: forToken
      });
    },
    ForOfStatement(node) {
      visitor.ForInStatement(node);
    },
    ForStatement(node) {
      const forToken = sourceCode.getFirstToken(node);
      const leftParenToken = sourceCode.getTokenAfter(forToken);
      const rightParenToken = sourceCode.getTokenBefore(node.body, {
        filter: isNotOpeningParenToken,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: leftParenToken,
        offset: 1,
        baseToken: forToken
      });
      offsets.setOffsetElementList({
        nodes: [node.init, node.test, node.update],
        baseNodeOrToken: leftParenToken,
        lastNodeOrToken: rightParenToken,
        offset: 1
      });
      const bodyFirstToken = sourceCode.getFirstToken(node.body);
      offsets.setOffsetToken({
        token: bodyFirstToken,
        offset: isOpeningBraceToken(bodyFirstToken) ? 0 : 1,
        baseToken: forToken
      });
    },
    FunctionDeclaration(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const leftParenToken = sourceCode.getTokenBefore(
        node.params[0] || node.returnType || sourceCode.getTokenBefore(node.body),
        {
          filter: isOpeningParenToken,
          includeComments: false
        }
      );
      let bodyBaseToken = null;
      if (firstToken.type === "Punctuator") {
        bodyBaseToken = sourceCode.getFirstToken(node.parent);
      } else {
        let tokenOffset = 0;
        for (const token of sourceCode.getTokensBetween(firstToken, leftParenToken)) {
          if (token.value === "<") {
            break;
          }

          if (token.value === "*" || (node.id && token.range[0] === node.id.range[0])) {
            tokenOffset = 1;
          }

          offsets.setOffsetToken({
            token,
            offset: tokenOffset,
            baseToken: firstToken
          });
        }
        bodyBaseToken = firstToken;
      }

      const rightParenToken = sourceCode.getTokenAfter(node.params[node.params.length - 1] || leftParenToken, {
        filter: isClosingParenToken,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: leftParenToken,
        offset: 1,
        baseToken: bodyBaseToken
      });
      offsets.setOffsetElementList({
        nodes: node.params,
        baseNodeOrToken: leftParenToken,
        lastNodeOrToken: rightParenToken,
        offset: 1
      });
      const bodyToken = sourceCode.getFirstToken(node.body);
      offsets.setOffsetToken({
        token: bodyToken,
        offset: 0,
        baseToken: bodyBaseToken
      });
    },
    FunctionExpression(node) {
      visitor.FunctionDeclaration(node);
    },
    IfStatement(node) {
      const [ifToken, ifLeftParenToken] = sourceCode.getFirstTokens(node, {
        count: 2,
        includeComments: false
      });
      const ifRightParenToken = sourceCode.getTokenBefore(node.consequent, {
        filter: isClosingParenToken,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: ifLeftParenToken,
        offset: 1,
        baseToken: ifToken
      });
      offsets.setOffsetToken({
        token: ifRightParenToken,
        offset: 0,
        baseToken: ifLeftParenToken
      });
      const consequentFirstToken = sourceCode.getFirstToken(node.consequent);
      offsets.setOffsetToken({
        token: consequentFirstToken,
        offset: isOpeningBraceToken(consequentFirstToken) ? 0 : 1,
        baseToken: ifToken
      });

      if (node.alternate != null) {
        const elseToken = sourceCode.getTokenAfter(node.consequent, {
          filter: isNotClosingParenToken,
          includeComments: false
        });
        offsets.setOffsetToken({
          token: elseToken,
          offset: 0,
          baseToken: ifToken
        });
        const alternateFirstToken = sourceCode.getFirstToken(node.alternate);
        offsets.setOffsetToken({
          token: alternateFirstToken,
          offset: isOpeningBraceToken(alternateFirstToken) ? 0 : 1,
          baseToken: elseToken
        });
      }
    },
    ImportDeclaration(node) {
      const importToken = sourceCode.getFirstToken(node);
      const tokens = sourceCode.getTokensBetween(importToken, node.source);
      const fromIndex = tokens.map(tok => tok.value).lastIndexOf("from");
      const { fromToken, beforeTokens, afterTokens } =
        fromIndex >= 0
          ? {
              fromToken: tokens[fromIndex],
              beforeTokens: tokens.slice(0, fromIndex),
              afterTokens: [...tokens.slice(fromIndex + 1), sourceCode.getFirstToken(node.source)]
            }
          : {
              fromToken: null,
              beforeTokens: [...tokens, sourceCode.getFirstToken(node.source)],
              afterTokens: []
            };
      const namedSpecifiers = [];
      for (const specifier of node.specifiers) {
        if (specifier.type === "ImportSpecifier") {
          namedSpecifiers.push(specifier);
          continue;
        }

        const removeTokens = sourceCode.getTokens(specifier);
        removeTokens.shift();
        for (const token of removeTokens) {
          const i = beforeTokens.indexOf(token);
          if (i < 0) {
            continue;
          }

          beforeTokens.splice(i, 1);
        }
      }

      if (namedSpecifiers.length) {
        const leftBrace = sourceCode.getTokenBefore(namedSpecifiers[0]);
        const rightBrace = sourceCode.getTokenAfter(namedSpecifiers[namedSpecifiers.length - 1], {
          filter: isClosingBraceToken,
          includeComments: false
        });
        offsets.setOffsetElementList({
          nodes: namedSpecifiers,
          baseNodeOrToken: leftBrace,
          lastNodeOrToken: rightBrace,
          offset: 1
        });
        for (const token of [...sourceCode.getTokensBetween(leftBrace, rightBrace), rightBrace]) {
          const i = beforeTokens.indexOf(token);
          if (i >= 0) {
            beforeTokens.splice(i, 1);
          }
        }
      }

      if (beforeTokens.every(tok => isOpeningBraceToken(tok) || isClosingBraceToken(tok))) {
        offsets.setOffsetToken({
          token: beforeTokens,
          offset: 0,
          baseToken: importToken
        });
      } else {
        offsets.setOffsetToken({
          token: beforeTokens,
          offset: 1,
          baseToken: importToken
        });
      }

      if (fromToken) {
        offsets.setOffsetToken({
          token: fromToken,
          offset: 0,
          baseToken: importToken
        });
        offsets.setOffsetToken({
          token: afterTokens,
          offset: 1,
          baseToken: fromToken
        });
      }

      const lastToken = sourceCode.getLastToken(node, {
        filter: isNotSemicolonToken,
        includeComments: false
      });
      const assertionTokens = sourceCode.getTokensBetween(node.source, lastToken);
      if (assertionTokens.length) {
        const assertToken = assertionTokens.shift();
        offsets.setOffsetToken({
          token: assertToken,
          offset: 0,
          baseToken: importToken
        });
        const assertionOpen = assertionTokens.shift();
        if (assertionOpen) {
          offsets.setOffsetToken({
            token: assertionOpen,
            offset: 1,
            baseToken: assertToken
          });
          offsets.setOffsetElementList({
            nodes: assertionTokens,
            baseNodeOrToken: assertionOpen,
            lastNodeOrToken: lastToken,
            offset: 1
          });
        }
      }
    },
    ImportExpression(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const rightToken = sourceCode.getLastToken(node);
      const leftToken = sourceCode.getTokenAfter(firstToken, {
        filter: isOpeningParenToken,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: leftToken,
        offset: 1,
        baseToken: firstToken
      });
      offsets.setOffsetElementList({
        nodes: [node.source],
        baseNodeOrToken: leftToken,
        lastNodeOrToken: rightToken,
        offset: 1
      });
    },
    ImportNamespaceSpecifier(node) {
      const tokens = sourceCode.getTokens(node);
      const firstToken = tokens.shift();
      offsets.setOffsetToken({
        token: tokens,
        offset: 1,
        baseToken: firstToken
      });
    },
    ImportSpecifier(node) {
      visitor.ExportSpecifier(node);
    },
    LabeledStatement(node) {
      const labelToken = sourceCode.getFirstToken(node);
      const colonToken = sourceCode.getTokenAfter(labelToken);
      const bodyToken = sourceCode.getTokenAfter(colonToken);
      offsets.setOffsetToken({
        token: [colonToken, bodyToken],
        offset: 1,
        baseToken: labelToken
      });
    },
    SvelteReactiveStatement(node) {
      visitor.LabeledStatement(node);
    },
    MemberExpression(node) {
      const objectToken = sourceCode.getFirstToken(node);
      if (node.type === "MemberExpression" && node.computed) {
        const leftBracketToken = sourceCode.getTokenBefore(node.property, {
          filter: isOpeningBracketToken,
          includeComments: false
        });
        const rightBracketToken = sourceCode.getTokenAfter(node.property, {
          filter: isClosingBracketToken,
          includeComments: false
        });
        for (const optionalToken of sourceCode.getTokensBetween(
          sourceCode.getLastToken(node.object),
          leftBracketToken,
          {
            filter: isOptionalToken,
            includeComments: false
          }
        )) {
          offsets.setOffsetToken({
            token: optionalToken,
            offset: 1,
            baseToken: objectToken
          });
        }
        offsets.setOffsetToken({
          token: leftBracketToken,
          offset: 1,
          baseToken: objectToken
        });
        offsets.setOffsetElementList({
          nodes: [node.property],
          baseNodeOrToken: leftBracketToken,
          lastNodeOrToken: rightBracketToken,
          offset: 1
        });
      } else {
        const dotToken = sourceCode.getTokenBefore(node.property);
        const propertyToken = sourceCode.getTokenAfter(dotToken);
        offsets.setOffsetToken({
          token: [dotToken, propertyToken],
          offset: 1,
          baseToken: objectToken
        });
      }
    },
    MetaProperty(node) {
      visitor.MemberExpression(node);
    },
    MethodDefinition(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const keyTokens = getFirstAndLastTokens({
        sourceCode,
        node: node.key
      });
      const prefixTokens = sourceCode.getTokensBetween(firstToken, keyTokens.firstToken);
      if (node.computed) {
        prefixTokens.pop();
      }

      offsets.setOffsetToken({
        token: prefixTokens,
        offset: 0,
        baseToken: firstToken
      });
      let lastKeyToken;
      if (node.computed) {
        const leftBracketToken = sourceCode.getTokenBefore(keyTokens.firstToken);
        const rightBracketToken = (lastKeyToken = sourceCode.getTokenAfter(keyTokens.lastToken));
        offsets.setOffsetToken({
          token: leftBracketToken,
          offset: 0,
          baseToken: firstToken
        });
        offsets.setOffsetElementList({
          nodes: [node.key],
          baseNodeOrToken: leftBracketToken,
          lastNodeOrToken: rightBracketToken,
          offset: 1
        });
      } else {
        offsets.setOffsetToken({
          token: keyTokens.firstToken,
          offset: 0,
          baseToken: firstToken
        });
        lastKeyToken = keyTokens.lastToken;
      }

      if (node.value) {
        const initToken = sourceCode.getFirstToken(node.value);
        offsets.setOffsetToken({
          token: [...sourceCode.getTokensBetween(lastKeyToken, initToken), initToken],
          offset: 1,
          baseToken: lastKeyToken
        });
      }
    },
    Property(node) {
      visitor.MethodDefinition(node);
    },
    NewExpression(node) {
      const typeArguments = node.typeArguments ?? node.typeParameters;
      const newToken = sourceCode.getFirstToken(node);
      const calleeTokens = getFirstAndLastTokens({
        sourceCode,
        node: node.callee
      });
      offsets.setOffsetToken({
        token: calleeTokens.firstToken,
        offset: 1,
        baseToken: newToken
      });

      if (typeArguments) {
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(typeArguments),
          offset: 1,
          baseToken: calleeTokens.firstToken
        });
      }

      const leftParenBefore = typeArguments || calleeTokens.lastToken;
      if (node.arguments.length || leftParenBefore.range[1] < node.range[1]) {
        const rightParenToken = sourceCode.getLastToken(node);
        const leftParenToken = sourceCode.getTokenAfter(leftParenBefore);
        offsets.setOffsetToken({
          token: leftParenToken,
          offset: 1,
          baseToken: calleeTokens.firstToken
        });
        offsets.setOffsetElementList({
          nodes: node.arguments,
          baseNodeOrToken: leftParenToken,
          lastNodeOrToken: rightParenToken,
          offset: 1
        });
      }
    },
    ObjectExpression(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const rightToken = sourceCode.getTokenAfter(node.properties[node.properties.length - 1] || firstToken, {
        filter: isClosingBraceToken,
        includeComments: false
      });
      offsets.setOffsetElementList({
        nodes: node.properties,
        baseNodeOrToken: firstToken,
        lastNodeOrToken: rightToken,
        offset: 1
      });
    },
    ObjectPattern(node) {
      visitor.ObjectExpression(node);
    },
    PropertyDefinition(node) {
      visitor.MethodDefinition(node);
    },
    ReturnStatement(node) {
      if (node.argument) {
        const firstToken = sourceCode.getFirstToken(node);
        const nextToken = sourceCode.getTokenAfter(firstToken);
        offsets.setOffsetToken({
          token: nextToken,
          offset: 1,
          baseToken: firstToken
        });
      }
    },
    ThrowStatement(node) {
      visitor.ReturnStatement(node);
    },
    SequenceExpression(node) {
      const firstToken = sourceCode.getFirstToken(node);
      offsets.setOffsetElementList({
        nodes: node.expressions,
        baseNodeOrToken: firstToken,
        lastNodeOrToken: null,
        offset: 0
      });
    },
    SwitchCase(node) {
      const caseToken = sourceCode.getFirstToken(node);
      if (node.test != null) {
        const testTokens = getFirstAndLastTokens({
          sourceCode,
          node: node.test
        });
        const colonToken = sourceCode.getTokenAfter(testTokens.lastToken);
        offsets.setOffsetToken({
          token: [testTokens.firstToken, colonToken],
          offset: 1,
          baseToken: caseToken
        });
      } else {
        const colonToken = sourceCode.getTokenAfter(caseToken);
        offsets.setOffsetToken({
          token: colonToken,
          offset: 1,
          baseToken: caseToken
        });
      }

      if (node.consequent.length === 1 && node.consequent[0].type === "BlockStatement") {
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(node.consequent[0]),
          offset: 0,
          baseToken: caseToken
        });
      } else {
        for (const statement of node.consequent) {
          offsets.setOffsetToken({
            token: getFirstAndLastTokens({
              sourceCode,
              node: statement
            }).firstToken,
            offset: 1,
            baseToken: caseToken
          });
        }
      }
    },
    SwitchStatement(node) {
      const switchToken = sourceCode.getFirstToken(node);
      const { firstToken: leftParenToken, lastToken: rightParenToken } = getFirstAndLastTokens({
        sourceCode,
        node: node.discriminant
      });
      const leftBraceToken = sourceCode.getTokenAfter(rightParenToken);
      const rightBraceToken = sourceCode.getLastToken(node);
      offsets.setOffsetToken({
        token: leftParenToken,
        offset: 1,
        baseToken: switchToken
      });
      offsets.setOffsetElementList({
        nodes: [node.discriminant],
        baseNodeOrToken: leftParenToken,
        lastNodeOrToken: rightParenToken,
        offset: 1
      });
      offsets.setOffsetToken({
        token: leftBraceToken,
        offset: 0,
        baseToken: switchToken
      });
      offsets.setOffsetElementList({
        nodes: node.cases,
        baseNodeOrToken: leftBraceToken,
        lastNodeOrToken: rightBraceToken,
        offset: options.switchCase
      });
    },
    TaggedTemplateExpression(node) {
      const tagTokens = getFirstAndLastTokens({
        sourceCode,
        node: node.tag
      });
      offsets.setOffsetToken({
        token: sourceCode.getFirstToken(node.quasi),
        offset: 1,
        baseToken: tagTokens.firstToken
      });
    },
    TemplateLiteral(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const quasiTokens = node.quasis.slice(1).map(quasi => sourceCode.getFirstToken(quasi));
      const expressionToken = node.quasis.slice(0, -1).map(quasi => sourceCode.getTokenAfter(quasi));
      offsets.setOffsetToken({
        token: quasiTokens,
        offset: 0,
        baseToken: firstToken
      });
      offsets.setOffsetToken({
        token: expressionToken,
        offset: 1,
        baseToken: firstToken
      });
    },
    TryStatement(node) {
      const tryToken = sourceCode.getFirstToken(node);
      const tryBlockToken = sourceCode.getFirstToken(node.block);
      offsets.setOffsetToken({
        token: tryBlockToken,
        offset: 0,
        baseToken: tryToken
      });

      if (node.handler != null) {
        const catchToken = sourceCode.getFirstToken(node.handler);
        offsets.setOffsetToken({
          token: catchToken,
          offset: 0,
          baseToken: tryToken
        });
      }

      if (node.finalizer != null) {
        const finallyToken = sourceCode.getTokenBefore(node.finalizer);
        const finallyBlockToken = sourceCode.getFirstToken(node.finalizer);
        offsets.setOffsetToken({
          token: [finallyToken, finallyBlockToken],
          offset: 0,
          baseToken: tryToken
        });
      }
    },
    UpdateExpression(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const nextToken = sourceCode.getTokenAfter(firstToken);
      offsets.setOffsetToken({
        token: nextToken,
        offset: 1,
        baseToken: firstToken
      });
    },
    VariableDeclaration(node) {
      offsets.setOffsetElementList({
        nodes: node.declarations,
        baseNodeOrToken: sourceCode.getFirstToken(node),
        lastNodeOrToken: null,
        offset: 1
      });
    },
    VariableDeclarator(node) {
      if (node.init != null) {
        const idToken = sourceCode.getFirstToken(node);
        const eqToken = sourceCode.getTokenAfter(node.id);
        const initToken = sourceCode.getTokenAfter(eqToken);
        offsets.setOffsetToken({
          token: [eqToken, initToken],
          offset: 1,
          baseToken: idToken
        });
      }
    },
    WhileStatement(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const leftParenToken = sourceCode.getTokenAfter(firstToken);
      const rightParenToken = sourceCode.getTokenBefore(node.body, {
        filter: isClosingParenToken,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: leftParenToken,
        offset: 1,
        baseToken: firstToken
      });
      offsets.setOffsetToken({
        token: rightParenToken,
        offset: 0,
        baseToken: leftParenToken
      });
      const bodyFirstToken = sourceCode.getFirstToken(node.body);
      offsets.setOffsetToken({
        token: bodyFirstToken,
        offset: isOpeningBraceToken(bodyFirstToken) ? 0 : 1,
        baseToken: firstToken
      });
    },
    WithStatement(node) {
      visitor.WhileStatement(node);
    },
    YieldExpression(node) {
      if (node.argument != null) {
        const [yieldToken, secondToken] = sourceCode.getFirstTokens(node, {
          count: 2,
          includeComments: false
        });
        offsets.setOffsetToken({
          token: secondToken,
          offset: 1,
          baseToken: yieldToken
        });

        if (node.delegate) {
          offsets.setOffsetToken({
            token: sourceCode.getTokenAfter(secondToken),
            offset: 1,
            baseToken: yieldToken
          });
        }
      }
    },
    DebuggerStatement() {},
    Identifier() {},
    ImportDefaultSpecifier() {},
    Literal() {},
    PrivateIdentifier() {},
    Super() {},
    TemplateElement() {},
    ThisExpression() {},
    ExpressionStatement() {},
    ChainExpression() {},
    EmptyStatement() {}
  };
  const commonVisitor = {
    ":statement, PropertyDefinition"(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const lastToken = sourceCode.getLastToken(node);
      if (isSemicolonToken(lastToken) && firstToken !== lastToken) {
        const next = sourceCode.getTokenAfter(lastToken);
        if (!next || lastToken.loc.start.line < next.loc.start.line) {
          offsets.setOffsetToken({
            token: lastToken,
            offset: 0,
            baseToken: firstToken
          });
        }
      }
    },
    ":expression"(node) {
      let leftToken = sourceCode.getTokenBefore(node);
      let rightToken = sourceCode.getTokenAfter(node);
      let firstToken = sourceCode.getFirstToken(node);
      while (leftToken && isOpeningParenToken(leftToken) && rightToken && isClosingParenToken(rightToken)) {
        offsets.setOffsetToken({
          token: firstToken,
          offset: 1,
          baseToken: leftToken
        });
        offsets.setOffsetToken({
          token: rightToken,
          offset: 0,
          baseToken: leftToken
        });
        firstToken = leftToken;
        leftToken = sourceCode.getTokenBefore(leftToken);
        rightToken = sourceCode.getTokenAfter(rightToken);
      }
    }
  };

  return {
    ...visitor,
    ...commonVisitor
  };
}
/** Checks whether given text is known button type */
function isOptionalToken(token) {
  return token.type === "Punctuator" && token.value === "?.";
}
