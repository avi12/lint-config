import path from "node:path";

import {
  findProperty,
  findVariable,
  getParent,
  getStaticPropertyName,
  getStringLiteralValue,
  hasAttribute,
  isDef,
  isProperty,
  isStringLiteral,
  isVElement,
  skipTSAsExpression
} from "#template-lint/src/support/vue/ast/ast.js";

const OUTDATED_PARSER_MESSAGE =
  "Use the latest vue-eslint-parser. See also https://eslint.vuejs.org/user-guide/#what-is-the-use-the-latest-vue-eslint-parser-error.";
const VUE_LIKE_PACKAGES = new Set(["vue", "@vue/composition-api", "@nuxtjs/composition-api", "#imports"]);
const NEVER_VUE_DEFINITIONS = new Set(["CatchClause", "ClassName", "FunctionName", "TDZ"]);
const COMPONENT_COMMENT = /@vue\/component/u;
const COMPONENT_TYPES = new Set(["mark", "export", "definition"]);
const FUNCTION_PROPERTY = "Property[value.type=/^(Arrow)?FunctionExpression$/] > :function";

function reportOutdatedParser(context) {
  if (path.extname(context.filename) === ".vue") {
    context.report({
      loc: {
        line: 1,
        column: 0
      },
      message: OUTDATED_PARSER_MESSAGE
    });
  }

  return {};
}

/** Runs `templateBodyVisitor` over the `<template>` and `scriptVisitor` over the script, as eslint-plugin-vue does */
export function defineTemplateBodyVisitor({ context, templateBodyVisitor, scriptVisitor, options }) {
  const { parserServices } = context.sourceCode;
  if (!parserServices.defineTemplateBodyVisitor) {
    return reportOutdatedParser(context);
  }

  return parserServices.defineTemplateBodyVisitor(templateBodyVisitor, scriptVisitor, options);
}

/** Runs `documentVisitor` over the whole SFC document */
export function defineDocumentVisitor({ context, documentVisitor, options }) {
  const { parserServices } = context.sourceCode;
  if (!parserServices.defineDocumentVisitor) {
    return reportOutdatedParser(context);
  }

  return parserServices.defineDocumentVisitor(documentVisitor, options);
}

/** Merges visitors into the first one, calling every listener of a shared key in order */
export function compositingVisitors(...visitors) {
  const [visitor, ...others] = visitors;
  for (const other of others) {
    for (const [key, listener] of Object.entries(other)) {
      const existing = visitor[key];
      visitor[key] = existing
        ? (...args) => {
            existing(...args);
            listener(...args);
          }
        : listener;
    }
  }

  return visitor;
}

/** The `<script setup>` element, or null */
export function getScriptSetupElement(context) {
  const documentFragment = context.sourceCode.parserServices.getDocumentFragment?.();
  if (!documentFragment) {
    return null;
  }

  const scripts = documentFragment.children.filter(child => isVElement(child) && child.name === "script");
  if (scripts.length === 2) {
    return (
      scripts.find(script =>
        hasAttribute({
          node: script,
          name: "setup"
        })
      ) ?? null
    );
  }

  const [script] = scripts;
  return script &&
    hasAttribute({
      node: script,
      name: "setup"
    })
    ? script
    : null;
}

/** Whether the file has a `<script setup>` */
export function isScriptSetup(context) {
  return Boolean(getScriptSetupElement(context));
}

function isVueFile(filename) {
  return filename.endsWith(".vue") || filename.endsWith(".jsx") || filename.endsWith(".tsx");
}

function isRequireFromVue(init) {
  const isRequire =
    init.type === "CallExpression" && init.callee.type === "Identifier" && init.callee.name === "require";
  if (!isRequire) {
    return null;
  }

  const [firstArgument] = init.arguments;
  const source = isStringLiteral(firstArgument) ? getStringLiteralValue({ node: firstArgument }) : null;
  return VUE_LIKE_PACKAGES.has(source);
}

/** Whether a callee resolves to a Vue export, or to a global, as eslint-plugin-vue's reference tracking decides */
function isGlobalOrImportedFromVue({ callee, context }) {
  const variable = findVariable({
    context,
    node: callee
  });
  if (variable === null || variable.defs.length !== 1) {
    return true;
  }

  const [definition] = variable.defs;
  const isNamedImport =
    definition.type === "ImportBinding" &&
    definition.node.type === "ImportSpecifier" &&
    definition.node.imported.type === "Identifier" &&
    definition.node.parent.type === "ImportDeclaration";
  if (isNamedImport) {
    return VUE_LIKE_PACKAGES.has(definition.node.parent.source.value);
  }

  const isDestructuredRequire =
    definition.type === "Variable" && definition.node.id.type === "ObjectPattern" && definition.node.init !== null;
  if (isDestructuredRequire) {
    const fromVue = isRequireFromVue(definition.node.init);
    if (fromVue !== null) {
      return fromVue;
    }
  }

  return !NEVER_VUE_DEFINITIONS.has(definition.type);
}

function isObjectArgument(node) {
  const lastArgument = node.arguments.at(-1);
  return Boolean(lastArgument) && skipTSAsExpression(lastArgument).type === "ObjectExpression";
}

function definitionTypeOfMember({ parent, callee }) {
  const calleeObject = skipTSAsExpression(callee.object);
  if (calleeObject.type !== "Identifier") {
    return null;
  }

  const propertyName = getStaticPropertyName(callee);
  const allowed = calleeObject.name === "Vue" ? ["component", "mixin", "extend"] : ["component", "mixin"];
  const isAllowedCall = propertyName && isObjectArgument(parent) && allowed.includes(propertyName);
  return isAllowedCall ? propertyName : null;
}

function definitionTypeOfCall({ context, parent, callee }) {
  if (callee.name === "defineNuxtComponent") {
    return isObjectArgument(parent) ? "defineNuxtComponent" : null;
  }

  const isVueFactory =
    (callee.name === "component" || callee.name === "createApp" || callee.name === "defineComponent") &&
    isGlobalOrImportedFromVue({
      callee,
      context
    });
  if (!isVueFactory) {
    return null;
  }

  return isObjectArgument(parent) ? callee.name : null;
}

/** `Vue.component('x', {})`, `defineComponent({})` and friends: the definition kind, or null */
export function getVueComponentDefinitionType({ context, node }) {
  const parent = getParent(node);
  if (parent.type !== "CallExpression") {
    return null;
  }

  const { callee } = parent;
  if (callee.type === "MemberExpression") {
    return definitionTypeOfMember({
      parent,
      callee
    });
  }

  if (callee.type === "Identifier") {
    return definitionTypeOfCall({
      context,
      parent,
      callee
    });
  }

  return null;
}

function isVueInstance(node) {
  const { callee } = node;
  return (
    node.type === "NewExpression" &&
    callee.type === "Identifier" &&
    callee.name === "Vue" &&
    node.arguments.length > 0 &&
    skipTSAsExpression(node.arguments[0]).type === "ObjectExpression"
  );
}

const componentComments = new WeakMap();

function getComponentComments(context) {
  let comments = componentComments.get(context);
  if (!comments) {
    comments = context.sourceCode.getAllComments().filter(comment => COMPONENT_COMMENT.test(comment.value));
    componentComments.set(context, comments);
  }

  return comments;
}

function exportedObjectType({ context, node, parent }) {
  const isComponentExport =
    isVueFile(context.filename) &&
    parent.declaration.type === "ObjectExpression" &&
    skipTSAsExpression(parent.declaration) === node;
  if (!isComponentExport) {
    return undefined;
  }

  const scriptSetup = getScriptSetupElement(context);
  const isInsideScriptSetup =
    scriptSetup && scriptSetup.range[0] <= parent.range[0] && parent.range[1] <= scriptSetup.range[1];
  return isInsideScriptSetup ? null : "export";
}

/** `export`, `definition`, `instance` or `mark` when an object literal is a Vue component or instance, else null */
export function getVueObjectType({ context, node }) {
  if (node.type !== "ObjectExpression") {
    return null;
  }

  const parent = getParent(node);
  if (parent.type === "ExportDefaultDeclaration") {
    const type = exportedObjectType({
      context,
      node,
      parent
    });
    if (type !== undefined) {
      return type;
    }
  }

  const isDefinition =
    parent.type === "CallExpression" &&
    getVueComponentDefinitionType({
      context,
      node
    }) !== null &&
    skipTSAsExpression(parent.arguments.at(-1)) === node;
  if (isDefinition) {
    return "definition";
  }

  const isInstance =
    parent.type === "NewExpression" && isVueInstance(parent) && skipTSAsExpression(parent.arguments[0]) === node;
  if (isInstance) {
    return "instance";
  }

  return getComponentComments(context).some(comment => comment.loc.end.line === node.loc.start.line - 1)
    ? "mark"
    : null;
}

/** Calls `callback` with every Vue component or instance object, on exit */
export function executeOnVue({ context, callback }) {
  return {
    "ObjectExpression:exit"(node) {
      const type = getVueObjectType({
        context,
        node
      });
      if (type && (COMPONENT_TYPES.has(type) || type === "instance")) {
        callback(node, type);
      }
    }
  };
}

function addSetupListeners({ visitor, vueVisitor, callVisitor, currentVue }) {
  const setups = new Set();
  vueVisitor[FUNCTION_PROPERTY] = node => {
    const property = node.parent;
    const vue = currentVue();
    const isOptionFunction = vue && property.parent === vue.node && property.value === node;
    if (isOptionFunction) {
      const name = getStaticPropertyName(property);
      if (name === "setup") {
        callVisitor("onSetupFunctionEnter")(node);
        setups.add(node);
      } else if (name === "render") {
        callVisitor("onRenderFunctionEnter")(node);
      }
    }

    callVisitor(FUNCTION_PROPERTY)(node);
  };

  if (!visitor.onSetupFunctionExit) {
    return;
  }

  vueVisitor[`${FUNCTION_PROPERTY}:exit`] = node => {
    if (!setups.has(node)) {
      return;
    }

    callVisitor("onSetupFunctionExit")(node);
    setups.delete(node);
  };
}

/**
 * Runs `visitor` only inside Vue component objects, adding `onVueObjectEnter`/`onVueObjectExit` and the setup and
 * render function events; listeners also receive the Vue object stack.
 */
export function defineVueVisitor({ context, visitor }) {
  let vueStack = null;
  function callVisitor(key) {
    return node => {
      if (vueStack && visitor[key]) {
        visitor[key](node, vueStack);
      }
    };
  }

  const vueVisitor = {};
  for (const key of Object.keys(visitor)) {
    vueVisitor[key] = node => callVisitor(key)(node);
  }

  vueVisitor.ObjectExpression = node => {
    const type = getVueObjectType({
      context,
      node
    });
    if (type) {
      vueStack = {
        node,
        type,
        parent: vueStack,
        get functional() {
          const functional = findProperty({
            node,
            name: "functional"
          });
          return functional !== null && (functional.value.type !== "Literal" || functional.value.value !== false);
        }
      };
      callVisitor("onVueObjectEnter")(node);
    }

    callVisitor("ObjectExpression")(node);
  };
  vueVisitor["ObjectExpression:exit"] = node => {
    callVisitor("ObjectExpression:exit")(node);

    if (!vueStack || vueStack.node !== node) {
      return;
    }

    callVisitor("onVueObjectExit")(node);
    vueStack = vueStack.parent;
  };
  const hasSetupListeners =
    visitor.onSetupFunctionEnter || visitor.onSetupFunctionExit || visitor.onRenderFunctionEnter;
  if (hasSetupListeners) {
    addSetupListeners({
      visitor,
      vueVisitor,
      callVisitor,
      currentVue: () => vueStack
    });
  }

  return vueVisitor;
}

/** The components registered in a component's `components` option */
export function getRegisteredComponents(componentObject) {
  const componentsNode = findProperty({
    node: componentObject,
    name: "components",
    isMatching: property => property.value.type === "ObjectExpression"
  });
  if (!componentsNode || componentsNode.value.type !== "ObjectExpression") {
    return [];
  }

  return componentsNode.value.properties
    .filter(isProperty)
    .map(node => {
      const name = getStaticPropertyName(node);
      return name
        ? {
            node,
            name
          }
        : null;
    })
    .filter(isDef);
}
