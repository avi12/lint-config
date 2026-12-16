import { getDirective, hasDirective, isVElement } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const SKIPPED_CHILD_DIRECTIVES = ["if", "else-if", "else", "for"];

function isUsingIterationVar({ vFor, vBindKey }) {
  if (vBindKey.value === null) {
    return false;
  }

  const { variables } = vFor.parent.parent;
  return vBindKey.value.references.some(reference =>
    variables.some(variable => variable.id.name === reference.id.name && variable.kind === "v-for")
  );
}

/** eslint-plugin-vue's `vue/no-v-for-template-key-on-child` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce that keys on `<template v-for>` are placed on the `<template>` tag"
    },
    fixable: null,
    schema: [],
    messages: {
      vForTemplateKeyPlacement: "`<template v-for>` key should be placed on the `<template>` tag."
    }
  },
  create(context) {
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VElement[name='template'] > VStartTag > VAttribute[directive=true][key.name.name='for']"(vFor) {
          const template = vFor.parent.parent;
          const vBindKeyOnTemplate = getDirective({
            node: template,
            name: "bind",
            argument: "key"
          });
          if (
            vBindKeyOnTemplate &&
            isUsingIterationVar({
              vFor,
              vBindKey: vBindKeyOnTemplate
            })
          ) {
            return;
          }

          for (const child of template.children) {
            const isSkipped =
              !isVElement(child) ||
              SKIPPED_CHILD_DIRECTIVES.some(directive =>
                hasDirective({
                  node: child,
                  name: directive
                })
              );
            if (isSkipped) {
              continue;
            }

            const vBindKeyOnChild = getDirective({
              node: child,
              name: "bind",
              argument: "key"
            });
            if (
              vBindKeyOnChild &&
              isUsingIterationVar({
                vFor,
                vBindKey: vBindKeyOnChild
              })
            ) {
              context.report({
                node: vBindKeyOnChild,
                loc: vBindKeyOnChild.loc,
                messageId: "vForTemplateKeyPlacement"
              });
            }
          }
        }
      }
    });
  }
};
