import { getAttribute, getDirective, hasDirective } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/no-template-key`: a `key` on a `<template>` without `v-for` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow `key` attribute on `<template>`",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      disallow: "'<template>' cannot be keyed. Place the key on real elements instead."
    }
  },
  create(context) {
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VElement[name='template']"(node) {
          const keyNode =
            getAttribute({
              node,
              name: "key"
            }) ??
            getDirective({
              node,
              name: "bind",
              argument: "key"
            });
          const isAllowed =
            !keyNode ||
            hasDirective({
              node,
              name: "for"
            });
          if (isAllowed) {
            return;
          }

          context.report({
            node: keyNode,
            loc: keyNode.loc,
            messageId: "disallow"
          });
        }
      }
    });
  }
};
