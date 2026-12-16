import coreRule from "#template-lint/rules/core/no-restricted-syntax.js";

/** eslint-plugin-vue's `vue/no-restricted-syntax`: the core rule applied to the `<template>` */
export default {
  meta: coreRule.meta,
  create(context) {
    return context.sourceCode.parserServices.defineTemplateBodyVisitor(coreRule.create(context));
  }
};
