import {
  isClosingBracketToken,
  isClosingParenToken,
  isNotClosingParenToken,
  isNotOpeningBraceToken,
  isOpeningBraceToken,
  isOpeningBracketToken,
  isOpeningParenToken,
  isSemicolonToken
} from "#template-lint/src/support/eslint-utils/token-predicates.js";
import { getFirstAndLastTokens, isBeginningOfLine } from "#template-lint/src/support/svelte/indent/commons.js";

/** Creates AST event handlers for svelte nodes */
export function defineVisitor(context) {
  const { offsets, sourceCode } = context;
  const visitor = {
    TSTypeAnnotation(node) {
      const [colonOrArrowToken, secondToken] = sourceCode.getFirstTokens(node, {
        count: 2,
        includeComments: false
      });
      const baseToken = sourceCode.getFirstToken(node.parent);
      offsets.setOffsetToken({
        token: [colonOrArrowToken, secondToken],
        offset: 1,
        baseToken
      });
      const before = sourceCode.getTokenBefore(colonOrArrowToken);
      if (before && before.value === "?") {
        offsets.setOffsetToken({
          token: before,
          offset: 1,
          baseToken
        });
      }
    },
    TSAsExpression(node) {
      const expressionTokens = getFirstAndLastTokens({
        sourceCode,
        node: node.expression
      });
      const asOrSatisfiesToken = sourceCode.getTokenAfter(expressionTokens.lastToken);
      offsets.setOffsetToken({
        token: [
          asOrSatisfiesToken,
          getFirstAndLastTokens({
            sourceCode,
            node: node.typeAnnotation
          }).firstToken
        ],
        offset: 1,
        baseToken: expressionTokens.firstToken
      });
    },
    TSSatisfiesExpression(node) {
      visitor.TSAsExpression(node);
    },
    TSTypeReference(node) {
      const typeArguments = node.typeArguments ?? node.typeParameters;
      if (typeArguments) {
        const firstToken = sourceCode.getFirstToken(node);
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(typeArguments),
          offset: 1,
          baseToken: firstToken
        });
      }
    },
    TSInstantiationExpression(node) {
      visitor.TSTypeReference(node);
    },
    TSTypeParameterInstantiation(node) {
      offsets.setOffsetElementList({
        nodes: node.params,
        baseNodeOrToken: sourceCode.getFirstToken(node),
        lastNodeOrToken: sourceCode.getLastToken(node),
        offset: 1
      });
    },
    TSTypeParameterDeclaration(node) {
      visitor.TSTypeParameterInstantiation(node);
    },
    TSTypeAliasDeclaration(node) {
      const typeToken = sourceCode.getFirstToken(node);
      const idToken = sourceCode.getFirstToken(node.id);
      offsets.setOffsetToken({
        token: idToken,
        offset: 1,
        baseToken: typeToken
      });
      let eqToken;
      if (node.typeParameters) {
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(node.typeParameters),
          offset: 1,
          baseToken: idToken
        });
        eqToken = sourceCode.getTokenAfter(node.typeParameters);
      } else {
        eqToken = sourceCode.getTokenAfter(node.id);
      }

      const initToken = sourceCode.getTokenAfter(eqToken);
      offsets.setOffsetToken({
        token: [eqToken, initToken],
        offset: 1,
        baseToken: idToken
      });
    },
    TSFunctionType(node) {
      const firstToken = sourceCode.getFirstToken(node);
      let currToken = firstToken;
      if (node.type === "TSConstructorType") {
        currToken = sourceCode.getTokenAfter(currToken);
        offsets.setOffsetToken({
          token: currToken,
          offset: 1,
          baseToken: firstToken
        });
      }

      if (node.typeParameters) {
        currToken = sourceCode.getTokenAfter(node.typeParameters);
        offsets.setOffsetToken({
          token: currToken,
          offset: 1,
          baseToken: firstToken
        });
      }

      const leftParenToken = currToken;
      const rightParenToken = sourceCode.getTokenAfter(node.params[node.params.length - 1] || leftParenToken, {
        filter: isClosingParenToken,
        includeComments: false
      });
      offsets.setOffsetElementList({
        nodes: node.params,
        baseNodeOrToken: leftParenToken,
        lastNodeOrToken: rightParenToken,
        offset: 1
      });
      const arrowToken = sourceCode.getTokenAfter(rightParenToken);
      offsets.setOffsetToken({
        token: arrowToken,
        offset: 1,
        baseToken: leftParenToken
      });
    },
    TSConstructorType(node) {
      visitor.TSFunctionType(node);
    },
    TSTypeLiteral(node) {
      offsets.setOffsetElementList({
        nodes: node.members,
        baseNodeOrToken: sourceCode.getFirstToken(node),
        lastNodeOrToken: sourceCode.getLastToken(node),
        offset: 1
      });
    },
    TSPropertySignature(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const keyTokens = getFirstAndLastTokens({
        sourceCode,
        node: node.key
      });
      let keyLast;
      if (node.computed) {
        const closeBracket = sourceCode.getTokenAfter(keyTokens.lastToken);
        offsets.setOffsetElementList({
          nodes: [node.key],
          baseNodeOrToken: firstToken,
          lastNodeOrToken: closeBracket,
          offset: 1
        });
        keyLast = closeBracket;
      } else {
        keyLast = keyTokens.lastToken;
      }

      if (node.typeAnnotation) {
        const typeAnnotationToken = sourceCode.getFirstToken(node.typeAnnotation);
        offsets.setOffsetToken({
          token: [...sourceCode.getTokensBetween(keyLast, typeAnnotationToken), typeAnnotationToken],
          offset: 1,
          baseToken: firstToken
        });
      } else if (node.optional) {
        const qToken = sourceCode.getLastToken(node);
        offsets.setOffsetToken({
          token: qToken,
          offset: 1,
          baseToken: firstToken
        });
      }
    },
    TSIndexSignature(node) {
      const leftBracketToken = sourceCode.getFirstToken(node);
      const rightBracketToken = sourceCode.getTokenAfter(
        node.parameters[node.parameters.length - 1] || leftBracketToken,
        {
          filter: isClosingBracketToken,
          includeComments: false
        }
      );
      offsets.setOffsetElementList({
        nodes: node.parameters,
        baseNodeOrToken: leftBracketToken,
        lastNodeOrToken: rightBracketToken,
        offset: 1
      });
      const keyLast = rightBracketToken;
      if (node.typeAnnotation) {
        const typeAnnotationToken = sourceCode.getFirstToken(node.typeAnnotation);
        offsets.setOffsetToken({
          token: [...sourceCode.getTokensBetween(keyLast, typeAnnotationToken), typeAnnotationToken],
          offset: 1,
          baseToken: leftBracketToken
        });
      }
    },
    TSArrayType(node) {
      const firstToken = sourceCode.getFirstToken(node);
      offsets.setOffsetToken({
        token: sourceCode.getLastTokens(node, {
          count: 2,
          includeComments: false
        }),
        offset: 0,
        baseToken: firstToken
      });
    },
    TSTupleType(node) {
      offsets.setOffsetElementList({
        nodes: node.elementTypes,
        baseNodeOrToken: sourceCode.getFirstToken(node),
        lastNodeOrToken: sourceCode.getLastToken(node),
        offset: 1
      });
    },
    TSQualifiedName(node) {
      const objectToken = sourceCode.getFirstToken(node);
      const dotToken = sourceCode.getTokenBefore(node.right);
      const propertyToken = sourceCode.getTokenAfter(dotToken);
      offsets.setOffsetToken({
        token: [dotToken, propertyToken],
        offset: 1,
        baseToken: objectToken
      });
    },
    TSIndexedAccessType(node) {
      const objectToken = sourceCode.getFirstToken(node);
      const leftBracketToken = sourceCode.getTokenBefore(node.indexType, {
        filter: isOpeningBracketToken,
        includeComments: false
      });
      const rightBracketToken = sourceCode.getTokenAfter(node.indexType, {
        filter: isClosingBracketToken,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: leftBracketToken,
        offset: 1,
        baseToken: objectToken
      });
      offsets.setOffsetElementList({
        nodes: [node.indexType],
        baseNodeOrToken: leftBracketToken,
        lastNodeOrToken: rightBracketToken,
        offset: 1
      });
    },
    TSUnionType(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const types = [...node.types];
      if (
        getFirstAndLastTokens({
          sourceCode,
          node: types[0]
        }).firstToken === firstToken
      ) {
        types.shift();
      }

      offsets.setOffsetElementList({
        nodes: types,
        baseNodeOrToken: firstToken,
        lastNodeOrToken: null,
        offset: isBeginningOfLine({
          sourceCode,
          node: firstToken
        })
          ? 0
          : 1
      });
    },
    TSIntersectionType(node) {
      visitor.TSUnionType(node);
    },
    TSMappedType(node) {
      const leftBraceToken = sourceCode.getFirstToken(node);
      const leftBracketToken = sourceCode.getTokenBefore(node.key || node.typeParameter);
      const rightBracketToken = sourceCode.getTokenAfter(node.nameType || node.constraint || node.typeParameter);
      offsets.setOffsetToken({
        token: [...sourceCode.getTokensBetween(leftBraceToken, leftBracketToken), leftBracketToken],
        offset: 1,
        baseToken: leftBraceToken
      });
      offsets.setOffsetElementList({
        nodes: [node.key, node.constraint, node.typeParameter, node.nameType],
        baseNodeOrToken: leftBracketToken,
        lastNodeOrToken: rightBracketToken,
        offset: 1
      });

      if (node.key && node.constraint) {
        const firstToken = sourceCode.getFirstToken(node.key);
        offsets.setOffsetToken({
          token: [
            ...sourceCode.getTokensBetween(firstToken, node.constraint),
            sourceCode.getFirstToken(node.constraint)
          ],
          offset: 1,
          baseToken: firstToken
        });
      }

      const rightBraceToken = sourceCode.getLastToken(node);
      if (node.typeAnnotation) {
        const typeAnnotationToken = sourceCode.getFirstToken(node.typeAnnotation);
        offsets.setOffsetToken({
          token: [...sourceCode.getTokensBetween(rightBracketToken, typeAnnotationToken), typeAnnotationToken],
          offset: 1,
          baseToken: leftBraceToken
        });
      } else {
        offsets.setOffsetToken({
          token: [...sourceCode.getTokensBetween(rightBracketToken, rightBraceToken)],
          offset: 1,
          baseToken: leftBraceToken
        });
      }

      offsets.setOffsetToken({
        token: rightBraceToken,
        offset: 0,
        baseToken: leftBraceToken
      });
    },
    TSTypeParameter(node) {
      const [firstToken, ...afterTokens] = sourceCode.getTokens(node);
      for (const child of [node.constraint, node.default]) {
        if (!child) {
          continue;
        }

        const [, ...removeTokens] = sourceCode.getTokens(child);
        for (const token of removeTokens) {
          const i = afterTokens.indexOf(token);
          if (i >= 0) {
            afterTokens.splice(i, 1);
          }
        }
      }
      const secondToken = afterTokens.shift();
      if (!secondToken) {
        return;
      }

      offsets.setOffsetToken({
        token: secondToken,
        offset: 1,
        baseToken: firstToken
      });

      if (secondToken.value === "extends") {
        let prevToken = null;
        let token = afterTokens.shift();
        while (token) {
          if (token.value === "=") {
            break;
          }

          offsets.setOffsetToken({
            token,
            offset: 1,
            baseToken: secondToken
          });
          prevToken = token;
          token = afterTokens.shift();
        }
        while (token) {
          offsets.setOffsetToken({
            token,
            offset: 1,
            baseToken: prevToken || secondToken
          });
          token = afterTokens.shift();
        }
      } else {
        offsets.setOffsetToken({
          token: afterTokens,
          offset: 1,
          baseToken: firstToken
        });
      }
    },
    TSConditionalType(node) {
      const checkTypeToken = sourceCode.getFirstToken(node);
      const extendsToken = sourceCode.getTokenAfter(node.checkType);
      const extendsTypeToken = sourceCode.getFirstToken(node.extendsType);
      offsets.setOffsetToken({
        token: extendsToken,
        offset: 1,
        baseToken: checkTypeToken
      });
      offsets.setOffsetToken({
        token: extendsTypeToken,
        offset: 1,
        baseToken: extendsToken
      });
      const questionToken = sourceCode.getTokenAfter(node.extendsType, {
        filter: isNotClosingParenToken,
        includeComments: false
      });
      const consequentToken = sourceCode.getTokenAfter(questionToken);
      const colonToken = sourceCode.getTokenAfter(node.trueType, {
        filter: isNotClosingParenToken,
        includeComments: false
      });
      const alternateToken = sourceCode.getTokenAfter(colonToken);
      let baseNode = node;
      let parent = baseNode.parent;
      while (parent && parent.type === "TSConditionalType" && parent.falseType === baseNode) {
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
    TSInterfaceDeclaration(node) {
      const interfaceToken = sourceCode.getFirstToken(node);
      offsets.setOffsetToken({
        token: sourceCode.getFirstToken(node.id),
        offset: 1,
        baseToken: interfaceToken
      });

      if (node.typeParameters != null) {
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(node.typeParameters),
          offset: 1,
          baseToken: sourceCode.getFirstToken(node.id)
        });
      }

      const hasExtends = node.extends != null && node.extends.length;
      if (hasExtends) {
        const extendsToken = sourceCode.getTokenBefore(node.extends[0]);
        offsets.setOffsetToken({
          token: extendsToken,
          offset: 1,
          baseToken: interfaceToken
        });
        offsets.setOffsetElementList({
          nodes: node.extends,
          baseNodeOrToken: extendsToken,
          lastNodeOrToken: null,
          offset: 1
        });
      }

      const bodyToken = sourceCode.getFirstToken(node.body);
      offsets.setOffsetToken({
        token: bodyToken,
        offset: 0,
        baseToken: interfaceToken
      });
    },
    TSInterfaceBody(node) {
      offsets.setOffsetElementList({
        nodes: node.body,
        baseNodeOrToken: sourceCode.getFirstToken(node),
        lastNodeOrToken: sourceCode.getLastToken(node),
        offset: 1
      });
    },
    TSClassImplements(node) {
      const typeArguments = node.typeArguments ?? node.typeParameters;
      if (typeArguments) {
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(typeArguments),
          offset: 1,
          baseToken: sourceCode.getFirstToken(node)
        });
      }
    },
    TSInterfaceHeritage(node) {
      visitor.TSClassImplements(node);
    },
    TSEnumDeclaration(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const idTokens = getFirstAndLastTokens({
        sourceCode,
        node: node.id
      });
      const prefixTokens = sourceCode.getTokensBetween(firstToken, idTokens.firstToken);
      offsets.setOffsetToken({
        token: prefixTokens,
        offset: 0,
        baseToken: firstToken
      });
      offsets.setOffsetToken({
        token: idTokens.firstToken,
        offset: 1,
        baseToken: firstToken
      });
      const leftBraceToken = sourceCode.getTokenAfter(idTokens.lastToken);
      const rightBraceToken = sourceCode.getLastToken(node);
      offsets.setOffsetToken({
        token: leftBraceToken,
        offset: 0,
        baseToken: firstToken
      });

      if (node.members) {
        offsets.setOffsetElementList({
          nodes: node.members,
          baseNodeOrToken: leftBraceToken,
          lastNodeOrToken: rightBraceToken,
          offset: 1
        });
      }
    },
    TSEnumBody(node) {
      const leftBraceToken = sourceCode.getFirstToken(node);
      const rightBraceToken = sourceCode.getLastToken(node);
      offsets.setOffsetElementList({
        nodes: node.members,
        baseNodeOrToken: leftBraceToken,
        lastNodeOrToken: rightBraceToken,
        offset: 1
      });
    },
    TSModuleDeclaration(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const idTokens = getFirstAndLastTokens({
        sourceCode,
        node: node.id
      });
      const prefixTokens = sourceCode.getTokensBetween(firstToken, idTokens.firstToken);
      offsets.setOffsetToken({
        token: prefixTokens,
        offset: 0,
        baseToken: firstToken
      });
      offsets.setOffsetToken({
        token: idTokens.firstToken,
        offset: 1,
        baseToken: firstToken
      });

      if (node.body) {
        const bodyFirstToken = sourceCode.getFirstToken(node.body);
        offsets.setOffsetToken({
          token: bodyFirstToken,
          offset: isOpeningBraceToken(bodyFirstToken) ? 0 : 1,
          baseToken: firstToken
        });
      }
    },
    TSModuleBlock(node) {
      visitor.TSInterfaceBody(node);
    },
    TSMethodSignature(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const keyTokens = getFirstAndLastTokens({
        sourceCode,
        node: node.key
      });
      let keyLast;
      if (node.computed) {
        const closeBracket = sourceCode.getTokenAfter(keyTokens.lastToken);
        offsets.setOffsetElementList({
          nodes: [node.key],
          baseNodeOrToken: firstToken,
          lastNodeOrToken: closeBracket,
          offset: 1
        });
        keyLast = closeBracket;
      } else {
        keyLast = keyTokens.lastToken;
      }

      const leftParenToken = sourceCode.getTokenAfter(keyLast, {
        filter: isOpeningParenToken,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: [...sourceCode.getTokensBetween(keyLast, leftParenToken), leftParenToken],
        offset: 1,
        baseToken: firstToken
      });
      const rightParenToken = sourceCode.getTokenAfter(node.params[node.params.length - 1] || leftParenToken, {
        filter: isClosingParenToken,
        includeComments: false
      });
      offsets.setOffsetElementList({
        nodes: node.params,
        baseNodeOrToken: leftParenToken,
        lastNodeOrToken: rightParenToken,
        offset: 1
      });

      if (node.returnType) {
        const typeAnnotationToken = sourceCode.getFirstToken(node.returnType);
        offsets.setOffsetToken({
          token: [...sourceCode.getTokensBetween(keyLast, typeAnnotationToken), typeAnnotationToken],
          offset: 1,
          baseToken: firstToken
        });
      }
    },
    TSCallSignatureDeclaration(node) {
      const firstToken = sourceCode.getFirstToken(node);
      let currToken = firstToken;
      if (node.type === "TSConstructSignatureDeclaration") {
        currToken = sourceCode.getTokenAfter(currToken);
        offsets.setOffsetToken({
          token: currToken,
          offset: 1,
          baseToken: firstToken
        });
      }

      if (node.typeParameters) {
        currToken = sourceCode.getTokenAfter(node.typeParameters);
        offsets.setOffsetToken({
          token: currToken,
          offset: 1,
          baseToken: firstToken
        });
      }

      const leftParenToken = currToken;
      const rightParenToken = sourceCode.getTokenAfter(node.params[node.params.length - 1] || leftParenToken, {
        filter: isClosingParenToken,
        includeComments: false
      });
      offsets.setOffsetElementList({
        nodes: node.params,
        baseNodeOrToken: leftParenToken,
        lastNodeOrToken: rightParenToken,
        offset: 1
      });

      if (node.returnType) {
        const typeAnnotationToken = sourceCode.getFirstToken(node.returnType);
        offsets.setOffsetToken({
          token: [...sourceCode.getTokensBetween(rightParenToken, typeAnnotationToken), typeAnnotationToken],
          offset: 1,
          baseToken: firstToken
        });
      }
    },
    TSConstructSignatureDeclaration(node) {
      visitor.TSCallSignatureDeclaration(node);
    },
    TSEmptyBodyFunctionExpression(node) {
      const firstToken = sourceCode.getFirstToken(node);
      let leftParenToken, bodyBaseToken;
      if (firstToken.type === "Punctuator") {
        leftParenToken = firstToken;
        bodyBaseToken = sourceCode.getFirstToken(node.parent);
      } else {
        let nextToken = sourceCode.getTokenAfter(firstToken);
        let nextTokenOffset = 0;
        while (nextToken && !isOpeningParenToken(nextToken) && nextToken.value !== "<") {
          if (nextToken.value === "*" || (node.id && nextToken.range[0] === node.id.range[0])) {
            nextTokenOffset = 1;
          }

          offsets.setOffsetToken({
            token: nextToken,
            offset: nextTokenOffset,
            baseToken: firstToken
          });
          nextToken = sourceCode.getTokenAfter(nextToken);
        }
        leftParenToken = nextToken;
        bodyBaseToken = firstToken;
      }

      const isAfterTypeParameters = !isOpeningParenToken(leftParenToken) && node.typeParameters;
      if (isAfterTypeParameters) {
        leftParenToken = sourceCode.getTokenAfter(node.typeParameters);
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
    },
    TSDeclareFunction(node) {
      visitor.TSEmptyBodyFunctionExpression(node);
    },
    TSTypeOperator(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const nextToken = sourceCode.getTokenAfter(firstToken);
      offsets.setOffsetToken({
        token: nextToken,
        offset: 1,
        baseToken: firstToken
      });
    },
    TSTypeQuery(node) {
      visitor.TSTypeOperator(node);
    },
    TSInferType(node) {
      visitor.TSTypeOperator(node);
    },
    TSTypePredicate(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const opToken = sourceCode.getTokenAfter(node.parameterName, {
        filter: isNotClosingParenToken,
        includeComments: false
      });
      const rightToken =
        node.typeAnnotation &&
        getFirstAndLastTokens({
          sourceCode,
          node: node.typeAnnotation
        }).firstToken;
      offsets.setOffsetToken({
        token: [opToken, rightToken],
        offset: 1,
        baseToken: getFirstAndLastTokens({
          sourceCode,
          node: firstToken
        }).firstToken
      });
    },
    TSAbstractMethodDefinition(node) {
      const { keyNode, valueNode } =
        node.type === "TSEnumMember"
          ? {
              keyNode: node.id,
              valueNode: node.initializer
            }
          : {
              keyNode: node.key,
              valueNode: node.value
            };
      const firstToken = sourceCode.getFirstToken(node);
      const keyTokens = getFirstAndLastTokens({
        sourceCode,
        node: keyNode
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
          nodes: [keyNode],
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

      if (valueNode != null) {
        const initToken = sourceCode.getFirstToken(valueNode);
        offsets.setOffsetToken({
          token: [...sourceCode.getTokensBetween(lastKeyToken, initToken), initToken],
          offset: 1,
          baseToken: lastKeyToken
        });
      }
    },
    TSAbstractPropertyDefinition(node) {
      visitor.TSAbstractMethodDefinition(node);
    },
    TSEnumMember(node) {
      visitor.TSAbstractMethodDefinition(node);
    },
    TSAbstractAccessorProperty(node) {
      visitor.TSAbstractMethodDefinition(node);
    },
    TSOptionalType(node) {
      offsets.setOffsetToken({
        token: sourceCode.getLastToken(node),
        offset: 1,
        baseToken: sourceCode.getFirstToken(node)
      });
    },
    TSNonNullExpression(node) {
      visitor.TSOptionalType(node);
    },
    TSJSDocNonNullableType(node) {
      visitor.TSOptionalType(node);
    },
    TSTypeAssertion(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const expressionToken = getFirstAndLastTokens({
        sourceCode,
        node: node.expression
      }).firstToken;
      offsets.setOffsetElementList({
        nodes: [node.typeAnnotation],
        baseNodeOrToken: firstToken,
        lastNodeOrToken: sourceCode.getTokenBefore(expressionToken),
        offset: 1
      });
      offsets.setOffsetToken({
        token: expressionToken,
        offset: 1,
        baseToken: firstToken
      });
    },
    TSImportType(node) {
      const typeArguments = node.typeArguments ?? node.typeParameters;
      const firstToken = sourceCode.getFirstToken(node);
      const leftParenToken = sourceCode.getTokenAfter(firstToken, {
        filter: isOpeningParenToken,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: leftParenToken,
        offset: 1,
        baseToken: firstToken
      });
      const args = [];
      if (node.source) {
        args.push(node.source);

        if (node.options) {
          args.push(node.options);
        }
      } else {
        args.push(node.argument || node.parameter);
      }

      const rightParenToken = sourceCode.getTokenAfter(args[args.length - 1], {
        filter: isClosingParenToken,
        includeComments: false
      });
      offsets.setOffsetElementList({
        nodes: args,
        baseNodeOrToken: leftParenToken,
        lastNodeOrToken: rightParenToken,
        offset: 1
      });

      if (node.qualifier) {
        const dotToken = sourceCode.getTokenBefore(node.qualifier);
        const propertyToken = sourceCode.getTokenAfter(dotToken);
        offsets.setOffsetToken({
          token: [dotToken, propertyToken],
          offset: 1,
          baseToken: firstToken
        });
      }

      if (typeArguments) {
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(typeArguments),
          offset: 1,
          baseToken: firstToken
        });
      }
    },
    TSParameterProperty(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const parameterToken = sourceCode.getFirstToken(node.parameter);
      offsets.setOffsetToken({
        token: [...sourceCode.getTokensBetween(firstToken, parameterToken), parameterToken],
        offset: 1,
        baseToken: firstToken
      });
    },
    TSImportEqualsDeclaration(node) {
      const importToken = sourceCode.getFirstToken(node);
      const idTokens = getFirstAndLastTokens({
        sourceCode,
        node: node.id
      });
      offsets.setOffsetToken({
        token: idTokens.firstToken,
        offset: 1,
        baseToken: importToken
      });
      const opToken = sourceCode.getTokenAfter(idTokens.lastToken);
      offsets.setOffsetToken({
        token: [opToken, sourceCode.getFirstToken(node.moduleReference)],
        offset: 1,
        baseToken: idTokens.lastToken
      });
    },
    TSExternalModuleReference(node) {
      const requireToken = sourceCode.getFirstToken(node);
      const leftParenToken = sourceCode.getTokenAfter(requireToken, {
        filter: isOpeningParenToken,
        includeComments: false
      });
      const rightParenToken = sourceCode.getLastToken(node);
      offsets.setOffsetToken({
        token: leftParenToken,
        offset: 1,
        baseToken: requireToken
      });
      offsets.setOffsetElementList({
        nodes: [node.expression],
        baseNodeOrToken: leftParenToken,
        lastNodeOrToken: rightParenToken,
        offset: 1
      });
    },
    TSExportAssignment(node) {
      const exportNode = sourceCode.getFirstToken(node);
      const exprTokens = getFirstAndLastTokens({
        sourceCode,
        node: node.expression
      });
      const opToken = sourceCode.getTokenBefore(exprTokens.firstToken);
      offsets.setOffsetToken({
        token: [opToken, exprTokens.firstToken],
        offset: 1,
        baseToken: exportNode
      });
    },
    TSNamedTupleMember(node) {
      const labelToken = sourceCode.getFirstToken(node);
      const elementTokens = getFirstAndLastTokens({
        sourceCode,
        node: node.elementType
      });
      offsets.setOffsetToken({
        token: [...sourceCode.getTokensBetween(labelToken, elementTokens.firstToken), elementTokens.firstToken],
        offset: 1,
        baseToken: labelToken
      });
    },
    TSRestType(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const nextToken = sourceCode.getTokenAfter(firstToken);
      offsets.setOffsetToken({
        token: nextToken,
        offset: 1,
        baseToken: firstToken
      });
    },
    TSNamespaceExportDeclaration(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const idToken = sourceCode.getFirstToken(node.id);
      offsets.setOffsetToken({
        token: [...sourceCode.getTokensBetween(firstToken, idToken), idToken],
        offset: 1,
        baseToken: firstToken
      });
    },
    TSTemplateLiteralType(node) {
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
    Decorator(node) {
      const [atToken, secondToken] = sourceCode.getFirstTokens(node, {
        count: 2,
        includeComments: false
      });
      offsets.setOffsetToken({
        token: secondToken,
        offset: 0,
        baseToken: atToken
      });
      const parent = node.parent;
      const { decorators } = parent;
      if (!decorators || decorators.length === 0) {
        return;
      }

      if (decorators[0] === node) {
        if (parent.range[0] === node.range[0]) {
          const startParentToken = sourceCode.getTokenAfter(decorators[decorators?.length - 1]);
          offsets.setOffsetToken({
            token: startParentToken,
            offset: 0,
            baseToken: atToken
          });
        } else {
          const startParentToken = sourceCode.getFirstToken(
            parent.parent &&
              (parent.parent.type === "ExportDefaultDeclaration" || parent.parent.type === "ExportNamedDeclaration") &&
              node.range[0] < parent.parent.range[0]
              ? parent.parent
              : parent
          );
          offsets.copyOffset({
            index: atToken.range[0],
            srcIndex: startParentToken.range[0]
          });
        }
      } else {
        offsets.setOffsetToken({
          token: atToken,
          offset: 0,
          baseToken: sourceCode.getFirstToken(decorators[0])
        });
      }
    },
    AccessorProperty(node) {
      const keyNode = node.key;
      const valueNode = node.value;
      const firstToken = sourceCode.getFirstToken(node);
      const keyTokens = getFirstAndLastTokens({
        sourceCode,
        node: keyNode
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
          nodes: [keyNode],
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

      if (valueNode != null) {
        const initToken = sourceCode.getFirstToken(valueNode);
        offsets.setOffsetToken({
          token: [...sourceCode.getTokensBetween(lastKeyToken, initToken), initToken],
          offset: 1,
          baseToken: lastKeyToken
        });
      }
    },
    StaticBlock(node) {
      const firstToken = sourceCode.getFirstToken(node);
      let next = sourceCode.getTokenAfter(firstToken);
      while (next && isNotOpeningBraceToken(next)) {
        offsets.setOffsetToken({
          token: next,
          offset: 0,
          baseToken: firstToken
        });
        next = sourceCode.getTokenAfter(next);
      }
      offsets.setOffsetToken({
        token: next,
        offset: 0,
        baseToken: firstToken
      });
      offsets.setOffsetElementList({
        nodes: node.body,
        baseNodeOrToken: next,
        lastNodeOrToken: sourceCode.getLastToken(node),
        offset: 1
      });
    },
    ImportAttribute(node) {
      const firstToken = sourceCode.getFirstToken(node);
      const keyTokens = getFirstAndLastTokens({
        sourceCode,
        node: node.key
      });
      const prefixTokens = sourceCode.getTokensBetween(firstToken, keyTokens.firstToken);
      offsets.setOffsetToken({
        token: prefixTokens,
        offset: 0,
        baseToken: firstToken
      });
      offsets.setOffsetToken({
        token: keyTokens.firstToken,
        offset: 0,
        baseToken: firstToken
      });
      const initToken = sourceCode.getFirstToken(node.value);
      offsets.setOffsetToken({
        token: [...sourceCode.getTokensBetween(keyTokens.lastToken, initToken), initToken],
        offset: 1,
        baseToken: keyTokens.lastToken
      });
    },
    TSAnyKeyword() {},
    TSBigIntKeyword() {},
    TSBooleanKeyword() {},
    TSNeverKeyword() {},
    TSNullKeyword() {},
    TSNumberKeyword() {},
    TSObjectKeyword() {},
    TSStringKeyword() {},
    TSSymbolKeyword() {},
    TSUndefinedKeyword() {},
    TSUnknownKeyword() {},
    TSVoidKeyword() {},
    TSAbstractKeyword() {},
    TSAsyncKeyword() {},
    TSPrivateKeyword() {},
    TSProtectedKeyword() {},
    TSPublicKeyword() {},
    TSReadonlyKeyword() {},
    TSStaticKeyword() {},
    TSDeclareKeyword() {},
    TSExportKeyword() {},
    TSIntrinsicKeyword() {},
    TSThisType() {},
    TSLiteralType() {}
  };
  const commonsVisitor = {
    ["TSTypeAliasDeclaration, TSCallSignatureDeclaration, TSConstructSignatureDeclaration, TSImportEqualsDeclaration," +
    "TSAbstractMethodDefinition, TSAbstractPropertyDefinition, AccessorProperty,  TSAbstractAccessorProperty, TSEnumMember," +
    "TSPropertySignature, TSIndexSignature, TSMethodSignature," +
    "TSAbstractClassProperty, ClassProperty"](node) {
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
    "*[type=/^TS/]"(node) {
      if (
        node.type !== "TSAnyKeyword" &&
        node.type !== "TSArrayType" &&
        node.type !== "TSBigIntKeyword" &&
        node.type !== "TSBooleanKeyword" &&
        node.type !== "TSConditionalType" &&
        node.type !== "TSConstructorType" &&
        node.type !== "TSFunctionType" &&
        node.type !== "TSImportType" &&
        node.type !== "TSIndexedAccessType" &&
        node.type !== "TSInferType" &&
        node.type !== "TSIntersectionType" &&
        node.type !== "TSIntrinsicKeyword" &&
        node.type !== "TSLiteralType" &&
        node.type !== "TSMappedType" &&
        node.type !== "TSNamedTupleMember" &&
        node.type !== "TSNeverKeyword" &&
        node.type !== "TSNullKeyword" &&
        node.type !== "TSNumberKeyword" &&
        node.type !== "TSObjectKeyword" &&
        node.type !== "TSOptionalType" &&
        node.type !== "TSRestType" &&
        node.type !== "TSStringKeyword" &&
        node.type !== "TSSymbolKeyword" &&
        node.type !== "TSTemplateLiteralType" &&
        node.type !== "TSThisType" &&
        node.type !== "TSTupleType" &&
        node.type !== "TSTypeLiteral" &&
        node.type !== "TSTypeOperator" &&
        node.type !== "TSTypePredicate" &&
        node.type !== "TSTypeQuery" &&
        node.type !== "TSTypeReference" &&
        node.type !== "TSUndefinedKeyword" &&
        node.type !== "TSUnionType" &&
        node.type !== "TSUnknownKeyword" &&
        node.type !== "TSVoidKeyword"
      ) {
        return;
      }

      const typeNode = node;
      if (typeNode.parent.type === "TSParenthesizedType") {
        return;
      }

      let leftToken = sourceCode.getTokenBefore(typeNode);
      let rightToken = sourceCode.getTokenAfter(typeNode);
      let firstToken = sourceCode.getFirstToken(typeNode);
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
  const extendsESVisitor = {
    ["ClassDeclaration[implements], ClassDeclaration[typeParameters], ClassDeclaration[superTypeParameters]," +
    "ClassExpression[implements], ClassExpression[typeParameters], ClassExpression[superTypeParameters]"](node) {
      if (node.typeParameters != null) {
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(node.typeParameters),
          offset: 1,
          baseToken: sourceCode.getFirstToken(node.id || node)
        });
      }

      const superTypeArguments = node.superTypeArguments ?? node.superTypeParameters;
      const hasSuperTypeArguments = superTypeArguments != null && node.superClass != null;
      if (hasSuperTypeArguments) {
        offsets.setOffsetToken({
          token: sourceCode.getFirstToken(superTypeArguments),
          offset: 1,
          baseToken: sourceCode.getFirstToken(node.superClass)
        });
      }

      const hasImplements = node.implements != null && node.implements.length;
      if (hasImplements) {
        const classToken = sourceCode.getFirstToken(node);
        const implementsToken = sourceCode.getTokenBefore(node.implements[0]);
        offsets.setOffsetToken({
          token: implementsToken,
          offset: 1,
          baseToken: classToken
        });
        offsets.setOffsetElementList({
          nodes: node.implements,
          baseNodeOrToken: implementsToken,
          lastNodeOrToken: null,
          offset: 1
        });
      }
    }
  };
  const deprecatedVisitor = {
    TSParenthesizedType(node) {
      offsets.setOffsetElementList({
        nodes: [node.typeAnnotation],
        baseNodeOrToken: sourceCode.getFirstToken(node),
        lastNodeOrToken: sourceCode.getLastToken(node),
        offset: 1
      });
    },
    ClassProperty(node) {
      visitor.TSAbstractMethodDefinition(node);
    },
    TSAbstractClassProperty(node) {
      visitor.TSAbstractMethodDefinition(node);
    }
  };

  return {
    ...visitor,
    ...commonsVisitor,
    ...extendsESVisitor,
    ...deprecatedVisitor
  };
}
