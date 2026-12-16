import {
  getStaticPropertyName,
  getStringLiteralValue,
  isStringLiteral
} from "#template-lint/src/support/vue/ast/ast.js";
import {
  compositingVisitors,
  defineTemplateBodyVisitor,
  defineVueVisitor,
  isScriptSetup
} from "#template-lint/src/support/vue/component/visitors.js";

function* iterateSetupReturnProperties(node) {
  for (const item of node.properties) {
    if (item.type !== "Property" || getStaticPropertyName(item) !== "setup") {
      continue;
    }

    yield* iteratePropertyValue(item.value);
  }
}

function* iterateObjectExpression(node) {
  let usedGetters;
  for (const item of node.properties) {
    if (item.type !== "Property") {
      continue;
    }

    const { key } = item;
    if (key.type !== "Identifier" && key.type !== "Literal" && key.type !== "TemplateLiteral") {
      continue;
    }

    const name = getStaticPropertyName(item);
    if (!name) {
      continue;
    }

    const hasMatchingGetter =
      item.kind === "set" &&
      node.properties.some(other => {
        if (other.type !== "Property" || other.kind !== "get") {
          return false;
        }

        usedGetters ??= new Set();

        if (usedGetters.has(other) || getStaticPropertyName(other) !== name) {
          return false;
        }

        usedGetters.add(other);
        return true;
      });
    if (!hasMatchingGetter) {
      yield name;
    }
  }
}

function* iterateReturnedObjects(statements) {
  for (const item of statements) {
    if (item.type === "ReturnStatement" && item.argument?.type === "ObjectExpression") {
      yield* iterateObjectExpression(item.argument);
    }
  }
}

function* iteratePropertyValue(value) {
  if (value.type === "ArrayExpression") {
    for (const item of value.elements) {
      const isLiteral = item && (item.type === "Literal" || item.type === "TemplateLiteral");
      const name = isLiteral ? getStringLiteralValue({ node: item }) : null;
      if (name) {
        yield name;
      }
    }

    return;
  }

  if (value.type === "ObjectExpression") {
    yield* iterateObjectExpression(value);
    return;
  }

  const isFunction = value.type === "FunctionExpression" || value.type === "ArrowFunctionExpression";
  if (!isFunction) {
    return;
  }

  if (value.body.type === "BlockStatement") {
    yield* iterateReturnedObjects(value.body.body);
  } else if (value.type === "ArrowFunctionExpression" && value.body.type === "ObjectExpression") {
    yield* iterateObjectExpression(value.body);
  }
}

/** eslint-plugin-vue's `vue/no-unused-refs`: a `ref` attribute nothing reads */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow unused refs"
    },
    fixable: null,
    schema: [],
    messages: {
      unused: "'{{name}}' is defined as ref, but never used."
    }
  },
  create(context) {
    const usedRefs = new Set();
    const defineRefs = [];
    let hasUnknown = false;
    function reportUnusedRefs() {
      for (const defineRef of defineRefs) {
        if (!usedRefs.has(defineRef.value)) {
          context.report({
            node: defineRef,
            messageId: "unused",
            data: {
              name: defineRef.value
            }
          });
        }
      }
    }

    function extractUsedForObjectPattern(node) {
      for (const property of node.properties) {
        const name = property.type === "Property" ? getStaticPropertyName(property) : null;
        if (!name) {
          hasUnknown = true;
          return;
        }

        usedRefs.add(name);
      }
    }

    function extractFromBinding(target) {
      if (target.type === "ObjectPattern") {
        extractUsedForObjectPattern(target);
      } else if (target.type === "Identifier") {
        hasUnknown = true;
      }
    }

    function extractUsedForPattern(refsNode) {
      let node = refsNode;
      while (node.parent.type === "ChainExpression") {
        node = node.parent;
      }

      const { parent } = node;
      switch (parent.type) {
        case "AssignmentExpression": {
          if (parent.right === node) {
            extractFromBinding(parent.left);
          }

          break;
        }

        case "VariableDeclarator": {
          if (parent.init === node) {
            extractFromBinding(parent.id);
          }

          break;
        }

        case "MemberExpression": {
          if (parent.object === node) {
            const name = getStaticPropertyName(parent);
            if (name) {
              usedRefs.add(name);
            } else {
              hasUnknown = true;
            }
          }

          break;
        }

        case "CallExpression": {
          if (parent.arguments.includes(node)) {
            hasUnknown = true;
          }

          break;
        }

        case "ForInStatement":
        case "ReturnStatement": {
          hasUnknown = true;
          break;
        }

        default:
      }
    }

    const scriptSetupVisitor = isScriptSetup(context)
      ? {
          Program() {
            const { globalScope } = context.sourceCode.scopeManager;
            if (!globalScope) {
              return;
            }

            const moduleScope = globalScope.childScopes.find(scope => scope.type === "module");
            const variables = [...globalScope.variables, ...(moduleScope?.variables ?? [])];
            for (const variable of variables) {
              if (variable.defs.length > 0) {
                usedRefs.add(variable.name);
              }
            }
          }
        }
      : {};
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VExpressionContainer(node) {
          if (hasUnknown) {
            return;
          }

          for (const reference of node.references) {
            if (!reference.variable && reference.id.name === "$refs") {
              extractUsedForPattern(reference.id);
            }
          }
        },
        "VAttribute[directive=false]"(node) {
          if (!hasUnknown && node.key.name === "ref" && node.value !== null) {
            defineRefs.push(node.value);
          }
        },
        "VElement[parent.type!='VElement']:exit"() {
          if (!hasUnknown) {
            reportUnusedRefs();
          }
        }
      },
      scriptVisitor: compositingVisitors(
        scriptSetupVisitor,
        defineVueVisitor({
          context,
          visitor: {
            onVueObjectEnter(node) {
              for (const name of iterateSetupReturnProperties(node)) {
                usedRefs.add(name);
              }
            }
          }
        }),
        {
          Identifier(id) {
            if (hasUnknown || id.name !== "$refs") {
              return;
            }

            const isMemberProperty = id.parent.type === "MemberExpression" && id.parent.property === id;
            extractUsedForPattern(isMemberProperty ? id.parent : id);
          },
          CallExpression(callExpression) {
            const [firstArgument] = callExpression.arguments;
            const isTemplateRefCall =
              firstArgument &&
              isStringLiteral(firstArgument) &&
              callExpression.callee.type === "Identifier" &&
              callExpression.callee.name === "useTemplateRef";
            if (!isTemplateRefCall) {
              return;
            }

            const name = getStringLiteralValue({ node: firstArgument });
            if (name !== null) {
              usedRefs.add(name);
            }
          }
        }
      )
    });
  }
};
