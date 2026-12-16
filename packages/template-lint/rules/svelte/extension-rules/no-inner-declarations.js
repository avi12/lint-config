const VALID_PARENTS = new Set(["Program", "StaticBlock", "ExportNamedDeclaration", "ExportDefaultDeclaration"]);
const VALID_BLOCK_STATEMENT_PARENTS = new Set(["FunctionDeclaration", "FunctionExpression", "ArrowFunctionExpression"]);
const FUNCTION_TYPES = new Set(["FunctionDeclaration", "FunctionExpression", "ArrowFunctionExpression"]);
const BLOCK_SCOPED_FUNCTIONS_VERSION = 2015;

/** The declaration's parent, seeing through the `<script>` element to the Svelte program as the core rule expects */
function parentOf(node) {
  return node.parent?.type === "SvelteScriptElement" ? node.parent.parent : node.parent;
}

function allowedBodyDescriptionOf(node) {
  for (let parent = parentOf(node); parent; parent = parent.parent) {
    if (parent.type === "StaticBlock") {
      return "class static block body";
    }

    if (FUNCTION_TYPES.has(parent.type)) {
      return "function body";
    }
  }

  return "program";
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    defaultOptions: ["functions", { blockScopedFunctions: "allow" }],
    schema: [
      {
        enum: ["functions", "both"]
      },
      {
        type: "object",
        properties: {
          blockScopedFunctions: {
            enum: ["allow", "disallow"]
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      moveDeclToRoot: "Move {{type}} declaration to {{body}} root."
    }
  },
  create(context) {
    const isBoth = context.options[0] === "both";
    const { blockScopedFunctions = "allow" } = context.options[1] ?? {};
    const ecmaVersion = context.languageOptions.ecmaVersion ?? Number.POSITIVE_INFINITY;
    const { sourceCode } = context;

    function check(node) {
      const parent = parentOf(node);
      const isFunctionBodyRoot =
        parent.type === "BlockStatement" && VALID_BLOCK_STATEMENT_PARENTS.has(parent.parent.type);
      const isAtRoot = isFunctionBodyRoot || VALID_PARENTS.has(parent.type);
      if (isAtRoot) {
        return;
      }

      context.report({
        node,
        messageId: "moveDeclToRoot",
        data: {
          type: node.type === "FunctionDeclaration" ? "function" : "variable",
          body: allowedBodyDescriptionOf(node)
        }
      });
    }

    return {
      FunctionDeclaration(node) {
        const isInStrictCode = sourceCode.getScope(node).upper.isStrict;
        const isBlockScoped =
          blockScopedFunctions === "allow" && ecmaVersion >= BLOCK_SCOPED_FUNCTIONS_VERSION && isInStrictCode;
        if (!isBlockScoped) {
          check(node);
        }
      },
      VariableDeclaration(node) {
        if (isBoth && node.kind === "var") {
          check(node);
        }
      }
    };
  }
};
