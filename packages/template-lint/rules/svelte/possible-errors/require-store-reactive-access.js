import { findVariable, isModuleScript } from "#template-lint/src/support/svelte/ast-utils.js";
import { createStoreChecker } from "#template-lint/src/support/svelte/store-references.js";

const EQUALITY_OPERATORS = new Set(["==", "!=", "===", "!=="]);
const LOGICAL_ASSIGNMENT_OPERATORS = new Set(["??=", "||=", "&&="]);
const VALUE_DIRECTIVE_KINDS = new Set(["Action", "Animation", "Transition"]);
const DESTRUCTURING_PATTERNS = new Set(["ObjectPattern", "ArrayPattern"]);

/**
 * Ported without eslint-plugin-svelte's type-aware branches: the template linter never has type information, so
 * nothing is known to be callable and no `??` store-existence check applies, exactly as in an untyped ESLint run.
 * @type {import("eslint").Rule.RuleModule}
 */
export default {
  meta: {
    type: "problem",
    fixable: "code",
    schema: [],
    messages: {
      usingRawStoreInText:
        "Use the $ prefix or the get function to access reactive values instead of accessing the raw store."
    }
  },
  create(context) {
    if (!context.sourceCode.parserServices.isSvelte) {
      return {};
    }

    const isStore = createStoreChecker(context);
    const moduleScripts = context.sourceCode.ast.body.filter(
      node => node.type === "SvelteScriptElement" && isModuleScript(node)
    );

    function canUseStorePrefix(node) {
      const variable = findVariable({
        context,
        node
      });
      if (variable?.scope.type !== "module") {
        return false;
      }

      return !moduleScripts.some(script => script.range[0] <= node.range[0] && node.range[1] <= script.range[1]);
    }

    function verifyExpression({ node, consistent, disableFix }) {
      if (
        !node ||
        !isStore(node, {
          consistent
        })
      ) {
        return;
      }

      const canFix = node.type === "Identifier" && !disableFix && canUseStorePrefix(node);
      context.report({
        node,
        messageId: "usingRawStoreInText",
        fix: canFix ? fixer => fixer.insertTextBefore(node, "$") : null
      });
    }

    function canAcceptStoreAttributeElement(node) {
      if (node.type !== "SvelteElement") {
        return false;
      }

      const isDomElement = node.kind === "html" || (node.kind === "special" && node.name.name === "svelte:element");
      return !isDomElement;
    }

    function canAcceptStoreMustache(node) {
      const attribute = node.parent;
      const isSoleNonCustomPropertyValue =
        attribute.type === "SvelteAttribute" && attribute.value.length <= 1 && !attribute.key.name.startsWith("--");
      if (!isSoleNonCustomPropertyValue) {
        return false;
      }

      return canAcceptStoreAttributeElement(attribute.parent.parent);
    }

    function verifyBinding(node) {
      const isComponentValueBinding =
        node.key.name.name !== "this" && canAcceptStoreAttributeElement(node.parent.parent);
      if (isComponentValueBinding) {
        return;
      }

      const isFunctionBindings = node.expression?.type === "SvelteFunctionBindingsExpression";
      const expressions = isFunctionBindings ? node.expression.expressions : [node.expression];
      for (const expression of expressions) {
        verifyExpression({
          node: expression,
          disableFix: node.shorthand
        });
      }
    }

    function verifyComparisonSide({ node, operator }) {
      verifyExpression({
        node,
        consistent: EQUALITY_OPERATORS.has(operator)
      });
    }

    return {
      SvelteMustacheTag(node) {
        if (canAcceptStoreMustache(node)) {
          return;
        }

        verifyExpression({ node: node.expression });
      },
      SvelteShorthandAttribute(node) {
        if (canAcceptStoreAttributeElement(node.parent.parent)) {
          return;
        }

        verifyExpression({
          node: node.value,
          disableFix: true
        });
      },
      SvelteSpreadAttribute(node) {
        verifyExpression({ node: node.argument });
      },
      SvelteDirective(node) {
        if (VALUE_DIRECTIVE_KINDS.has(node.kind)) {
          if (node.key.name.type === "Identifier") {
            verifyExpression({ node: node.key.name });
          }
        } else if (node.kind === "Binding") {
          verifyBinding(node);
        } else if (node.kind === "Class") {
          verifyExpression({
            node: node.expression,
            disableFix: node.shorthand,
            consistent: true
          });
        } else if (node.kind === "EventHandler") {
          verifyExpression({ node: node.expression });
        }
      },
      SvelteStyleDirective(node) {
        if (node.shorthand && node.key.name.type === "Identifier") {
          verifyExpression({
            node: node.key.name,
            disableFix: true
          });
        }
      },
      SvelteSpecialDirective(node) {
        if (node.kind === "this") {
          verifyExpression({ node: node.expression });
        }
      },
      "SvelteIfBlock, SvelteAwaitBlock"(node) {
        verifyExpression({
          node: node.expression,
          consistent: true
        });
      },
      SvelteEachBlock(node) {
        verifyExpression({ node: node.expression });
      },
      "IfStatement, WhileStatement, DoWhileStatement, ConditionalExpression, ForStatement"(node) {
        verifyExpression({
          node: node.test,
          consistent: true
        });
      },
      "ForInStatement, ForOfStatement"(node) {
        verifyExpression({ node: node.right });
      },
      SwitchStatement(node) {
        verifyExpression({ node: node.discriminant });
      },
      "CallExpression, NewExpression"(node) {
        if (node.callee.type !== "Super") {
          verifyExpression({ node: node.callee });
        }
      },
      UnaryExpression(node) {
        verifyExpression({
          node: node.argument,
          consistent: node.operator === "!" || node.operator === "typeof"
        });
      },
      "UpdateExpression, SpreadElement"(node) {
        verifyExpression({ node: node.argument });
      },
      AssignmentExpression(node) {
        if (LOGICAL_ASSIGNMENT_OPERATORS.has(node.operator)) {
          verifyExpression({
            node: node.left,
            disableFix: true,
            consistent: false
          });

          if (!isStore(node.left)) {
            verifyExpression({ node: node.right });
          }

          return;
        }

        if (node.operator === "=") {
          return;
        }

        if (!DESTRUCTURING_PATTERNS.has(node.left.type)) {
          verifyExpression({ node: node.left });
        }

        verifyExpression({ node: node.right });
      },
      BinaryExpression(node) {
        if (node.left.type !== "PrivateIdentifier") {
          verifyComparisonSide({
            node: node.left,
            operator: node.operator
          });
        }

        verifyComparisonSide({
          node: node.right,
          operator: node.operator
        });
      },
      LogicalExpression(node) {
        verifyExpression({
          node: node.left,
          consistent: true
        });
      },
      TemplateLiteral(node) {
        for (const expression of node.expressions) {
          verifyExpression({ node: expression });
        }
      },
      TaggedTemplateExpression(node) {
        verifyExpression({ node: node.tag });
      },
      "Property, PropertyDefinition, MethodDefinition"(node) {
        if (node.key.type !== "PrivateIdentifier" && node.computed) {
          verifyExpression({ node: node.key });
        }
      },
      ImportExpression(node) {
        verifyExpression({ node: node.source });
      },
      AwaitExpression(node) {
        verifyExpression({
          node: node.argument,
          consistent: true
        });
      }
    };
  }
};
