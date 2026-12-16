import { isEmptyValueDirective } from "#template-lint/src/support/vue/template/template-attributes.js";

/** Reports a directive's argument as `unexpectedArgument` */
export function reportArgument({ context, node }) {
  if (!node.key.argument) {
    return;
  }

  context.report({
    node: node.key.argument,
    messageId: "unexpectedArgument"
  });
}

/** Reports the span of a directive's modifiers as the given message */
export function reportModifiers({ context, node, messageId = "unexpectedModifier" }) {
  const lastModifier = node.key.modifiers.at(-1);
  if (!lastModifier) {
    return;
  }

  context.report({
    node,
    loc: {
      start: node.key.modifiers[0].loc.start,
      end: lastModifier.loc.end
    },
    messageId
  });
}

/** Reports a directive's value as `unexpectedValue` */
export function reportValue({ context, node }) {
  if (!node.value) {
    return;
  }

  context.report({
    node: node.value,
    messageId: "unexpectedValue"
  });
}

/** Whether a directive has no value or an empty one */
export function isMissingValue({ context, node }) {
  return (
    !node.value ||
    isEmptyValueDirective({
      node,
      context
    })
  );
}

/** Reports a directive with no value as the given message */
export function reportMissingValue({ context, node, messageId = "expectedValue" }) {
  if (
    !isMissingValue({
      context,
      node
    })
  ) {
    return;
  }

  context.report({
    node,
    messageId
  });
}

/** A visitor for one directive name, inside the `<template>` */
export function directiveVisitor({ context, name, visit }) {
  return context.sourceCode.parserServices.defineTemplateBodyVisitor({
    [`VAttribute[directive=true][key.name.name='${name}']`]: visit
  });
}

/** The rule body shared by `v-cloak`, `v-once` and `v-pre`: no argument, modifier or value */
export function createBareDirectiveRule(name) {
  return context =>
    directiveVisitor({
      context,
      name,
      visit(node) {
        reportArgument({
          context,
          node
        });
        reportModifiers({
          context,
          node
        });
        reportValue({
          context,
          node
        });
      }
    });
}

/** The rule body shared by `v-html`, `v-text` and `v-show`: no argument or modifier, a value required */
export function createValueDirectiveRule({ name, visit }) {
  return context =>
    directiveVisitor({
      context,
      name,
      visit(node) {
        reportArgument({
          context,
          node
        });
        reportModifiers({
          context,
          node
        });
        reportMissingValue({
          context,
          node
        });
        visit?.({
          context,
          node
        });
      }
    });
}
