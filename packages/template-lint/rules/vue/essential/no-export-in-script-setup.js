import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

function isTypeOnlyExport(node) {
  if (node.exportKind === "type") {
    return true;
  }

  return (
    node.type === "ExportNamedDeclaration" &&
    node.specifiers.length > 0 &&
    node.specifiers.every(specifier => specifier.exportKind === "type")
  );
}

/** eslint-plugin-vue's `vue/no-export-in-script-setup` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow `export` in `<script setup>`"
    },
    fixable: null,
    schema: [],
    messages: {
      forbidden: "`<script setup>` cannot contain ES module exports."
    }
  },
  create(context) {
    function verify({ node, loc }) {
      if (isTypeOnlyExport(node)) {
        return;
      }

      context.report({
        node,
        loc,
        messageId: "forbidden"
      });
    }

    return defineScriptSetupVisitor({
      context,
      visitor: {
        ExportAllDeclaration: node =>
          verify({
            node,
            loc: node.loc
          }),
        ExportDefaultDeclaration: node =>
          verify({
            node,
            loc: node.loc
          }),
        ExportNamedDeclaration: node =>
          verify({
            node,
            loc: node.declaration ? context.sourceCode.getFirstToken(node).loc : node.loc
          })
      }
    });
  }
};
