import { getStringLiteralValue, isStringLiteral } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const LEADING_SPACE = /^\s/u;
const TRAILING_SPACE = /\s$/u;
const SPACES = /\s+/gu;

function isStaticClassTemplateElement({ templateElement, index, templateLiteral }) {
  const value = templateElement.value.cooked;
  return (
    value.trim() !== "" &&
    (index === 0 || LEADING_SPACE.test(value)) &&
    (index === templateLiteral.expressions.length || TRAILING_SPACE.test(value))
  );
}

function isTrueKey(property) {
  return (
    property.type === "Property" &&
    property.value.type === "Literal" &&
    property.value.value === true &&
    (isStringLiteral(property.key) || (property.key.type === "Identifier" && !property.computed))
  );
}

function findStaticClasses(expressionNode) {
  if (expressionNode.type === "TemplateLiteral" && expressionNode.expressions.length > 0) {
    return expressionNode.quasis.filter((templateElement, index) =>
      isStaticClassTemplateElement({
        templateElement,
        index,
        templateLiteral: expressionNode
      })
    );
  }

  if (isStringLiteral(expressionNode)) {
    return [expressionNode];
  }

  if (expressionNode.type === "ArrayExpression") {
    return expressionNode.elements.flatMap(element =>
      element === null || element.type === "SpreadElement" ? [] : findStaticClasses(element)
    );
  }

  if (expressionNode.type === "ObjectExpression") {
    return expressionNode.properties.flatMap(property => (isTrueKey(property) ? [property.key] : []));
  }

  return [];
}

function getStaticClassName(staticClassNameNode) {
  if (staticClassNameNode.type === "Identifier") {
    return staticClassNameNode.name;
  }

  if (staticClassNameNode.type === "TemplateElement") {
    const value = staticClassNameNode.value.cooked;
    return value === null ? null : value.trim().replaceAll(SPACES, " ");
  }

  return getStringLiteralValue({
    node: staticClassNameNode,
    shouldOnlyAcceptStrings: true
  });
}

function isStaticClassAttribute(attributeNode) {
  return !attributeNode.directive && attributeNode.key.name === "class" && attributeNode.value !== null;
}

function* removeNodeWithComma({ fixer, tokenStore, node }) {
  const previousToken = tokenStore.getTokenBefore(node);
  if (previousToken.type === "Punctuator" && previousToken.value === ",") {
    yield fixer.removeRange([previousToken.range[0], node.range[1]]);
    return;
  }

  const [nextToken, nextNextToken] = tokenStore.getTokensAfter(node, { count: 2 });
  const isFollowedByComma =
    nextToken.type === "Punctuator" &&
    nextToken.value === "," &&
    (nextNextToken.type !== "Punctuator" || (nextNextToken.value !== "]" && nextNextToken.value !== "}"));
  if (isFollowedByComma) {
    yield fixer.removeRange([node.range[0], nextNextToken.range[0]]);
    return;
  }

  yield fixer.remove(node);
}

/** eslint-plugin-vue's `vue/prefer-separate-static-class`: static class names inside `:class` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "require static class names in template to be in a separate `class` attribute"
    },
    fixable: "code",
    schema: [],
    messages: {
      preferSeparateStaticClass: 'Static class "{{className}}" should be in a static `class` attribute.'
    }
  },
  create(context) {
    function* removeFromClassDirective({ fixer, attributeNode, expressionNode, staticClassNameNode, state }) {
      if (isStringLiteral(expressionNode)) {
        yield fixer.remove(attributeNode);
        state.isDynamicClassDirectiveRemoved = true;
        return;
      }

      const listElement =
        staticClassNameNode.parent.type === "Property" ? staticClassNameNode.parent : staticClassNameNode;
      const listNode = listElement.parent;
      if (listNode.type !== "ArrayExpression" && listNode.type !== "ObjectExpression") {
        return;
      }

      const elements = listNode.type === "ObjectExpression" ? listNode.properties : listNode.elements;
      const isOnlyElement = listNode === expressionNode && elements.length === 1;
      if (isOnlyElement) {
        yield fixer.remove(attributeNode);
        state.isDynamicClassDirectiveRemoved = true;
        return;
      }

      yield* removeNodeWithComma({
        fixer,
        tokenStore: context.sourceCode.parserServices.getTemplateBodyTokenStore(),
        node: elements.length === 1 ? listNode : listElement
      });
    }

    function* addToClassAttribute({ fixer, attributeNode, className, state }) {
      const existingStaticClassAttribute = attributeNode.parent.attributes.find(isStaticClassAttribute);
      if (existingStaticClassAttribute) {
        const literalNode = existingStaticClassAttribute.value;
        yield fixer.replaceText(literalNode, `"${literalNode.value} ${className}"`);
        return;
      }

      const separator = state.isDynamicClassDirectiveRemoved ? "" : " ";
      yield fixer.insertTextBefore(attributeNode, `class="${className}"${separator}`);
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true] > VDirectiveKey[name.name='bind'][argument.name='class']"(directiveKeyNode) {
          if (directiveKeyNode.modifiers.some(modifier => modifier.name === "attr" || modifier.name === "prop")) {
            return;
          }

          const attributeNode = directiveKeyNode.parent;
          const expressionNode = attributeNode.value?.expression;
          if (!expressionNode) {
            return;
          }

          for (const staticClassNameNode of findStaticClasses(expressionNode)) {
            const className = getStaticClassName(staticClassNameNode);
            if (className === null) {
              continue;
            }

            context.report({
              node: staticClassNameNode,
              messageId: "preferSeparateStaticClass",
              data: {
                className
              },
              *fix(fixer) {
                if (staticClassNameNode.type === "TemplateElement") {
                  return;
                }

                const state = { isDynamicClassDirectiveRemoved: false };
                yield* removeFromClassDirective({
                  fixer,
                  attributeNode,
                  expressionNode,
                  staticClassNameNode,
                  state
                });
                yield* addToClassAttribute({
                  fixer,
                  attributeNode,
                  className,
                  state
                });
              }
            });
          }
        }
      }
    });
  }
};
