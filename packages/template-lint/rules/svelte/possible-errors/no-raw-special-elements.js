const INVALID_HTML_ELEMENTS = new Set(["head", "body", "window", "document", "element", "options"]);
const VALID_PREFIX = "svelte:";
const START_TAG_OPEN_LENGTH = "<".length;
const END_TAG_OPEN_LENGTH = "</".length;

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    fixable: "code",
    schema: [],
    messages: {
      deprecatedElement: "Special {{name}} element is deprecated in v5, use svelte:{{name}} instead."
    }
  },
  create(context) {
    return {
      'SvelteElement[kind="html"]'(node) {
        const { name } = node.name;
        if (!INVALID_HTML_ELEMENTS.has(name)) {
          return;
        }

        context.report({
          node,
          messageId: "deprecatedElement",
          data: {
            name
          },
          *fix(fixer) {
            const { endTag } = node;
            yield fixer.insertTextBeforeRange([node.range[0] + START_TAG_OPEN_LENGTH, node.range[1]], VALID_PREFIX);

            if (endTag) {
              yield fixer.insertTextBeforeRange([endTag.range[0] + END_TAG_OPEN_LENGTH, endTag.range[1]], VALID_PREFIX);
            }
          }
        });
      }
    };
  }
};
