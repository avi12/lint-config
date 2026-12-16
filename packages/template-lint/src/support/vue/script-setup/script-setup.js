import { getStaticPropertyName } from "#template-lint/src/support/vue/ast/ast.js";
import {
  getComponentEmitsFromDefineEmits,
  getComponentModelFromDefineModel,
  getComponentPropsFromDefineProps,
  getComponentSlotsFromDefineSlots,
  getObjectOrArray,
  hasWithDefaults
} from "#template-lint/src/support/vue/component/component-definitions.js";
import { getScriptSetupElement } from "#template-lint/src/support/vue/component/visitors.js";

const MACRO_STATEMENT = "Program > VariableDeclaration > VariableDeclarator, Program > ExpressionStatement";

function collectPropExpressions({ context, node, result, visited }) {
  const object = getObjectOrArray({
    context,
    node
  });
  if (object?.type !== "ObjectExpression") {
    return false;
  }

  if (visited.has(object)) {
    return true;
  }

  visited.add(object);
  let isResolved = true;
  for (const property of object.properties) {
    if (property.type === "SpreadElement") {
      isResolved =
        collectPropExpressions({
          context,
          node: property.argument,
          result,
          visited
        }) && isResolved;
      continue;
    }

    const name = getStaticPropertyName(property);
    if (name === null) {
      isResolved = false;
      continue;
    }

    result[name] = property.value;
  }

  return isResolved;
}

/** The default expressions `withDefaults` gives, and whether some could not be resolved statically */
export function getWithDefaultsPropExpressions({ context, node }) {
  const props = {};
  const defaults = hasWithDefaults(node) ? node.parent.arguments[1] : null;
  if (!defaults) {
    return {
      props,
      hasUnknown: false
    };
  }

  return {
    props,
    hasUnknown: !collectPropExpressions({
      context,
      node: defaults,
      result: props,
      visited: new Set()
    })
  };
}

export function getLeftOfDefineProps(node) {
  const target = hasWithDefaults(node) ? node.parent : node;
  if (!target.parent) {
    return null;
  }

  return target.parent.type === "VariableDeclarator" && target.parent.init === target ? target.parent.id : null;
}

/** The props given a default through `const { a = 1 } = defineProps()` destructuring */
export function getDefaultPropExpressionsForPropsDestructure(node) {
  const result = Object.create(null);
  const left = getLeftOfDefineProps(node);
  if (left?.type !== "ObjectPattern") {
    return result;
  }

  for (const property of left.properties) {
    if (property.type !== "Property" || property.value.type !== "AssignmentPattern") {
      continue;
    }

    const name = getStaticPropertyName(property);
    if (name !== null) {
      result[name] = {
        prop: property,
        expression: property.value.right
      };
    }
  }

  return result;
}

export function candidateOf(node) {
  return node.type === "VariableDeclarator" ? node.init : node.expression;
}

function emptyParam() {
  return undefined;
}

const MACROS = [
  {
    name: "defineProps",
    enter: "onDefinePropsEnter",
    exit: "onDefinePropsExit",
    isMacroNode: (candidate, node) => candidate === node || (hasWithDefaults(node) && candidate === node.parent),
    buildParam: (context, node) =>
      getComponentPropsFromDefineProps({
        context,
        node
      })
  },
  {
    name: "defineEmits",
    enter: "onDefineEmitsEnter",
    exit: "onDefineEmitsExit",
    buildParam: (context, node) =>
      getComponentEmitsFromDefineEmits({
        context,
        node
      })
  },
  {
    name: "defineOptions",
    enter: "onDefineOptionsEnter",
    exit: "onDefineOptionsExit"
  },
  {
    name: "defineSlots",
    enter: "onDefineSlotsEnter",
    exit: "onDefineSlotsExit",
    buildParam: (context, node) =>
      getComponentSlotsFromDefineSlots({
        context,
        node
      })
  },
  {
    name: "defineExpose",
    enter: "onDefineExposeEnter",
    exit: "onDefineExposeExit"
  },
  {
    name: "defineModel",
    enter: "onDefineModelEnter",
    exit: "onDefineModelExit",
    buildParam: (context, node) =>
      getComponentModelFromDefineModel({
        context,
        node
      })
  }
];

function addMacroListeners({ context, scriptSetupVisitor, macros, callVisitor, isInScriptSetup }) {
  const params = new Map();
  let candidateMacro = null;
  scriptSetupVisitor[MACRO_STATEMENT] = node => {
    candidateMacro ??= candidateOf(node);
  };
  scriptSetupVisitor[`${MACRO_STATEMENT}:exit`] = node => {
    if (candidateMacro === candidateOf(node)) {
      candidateMacro = null;
    }
  };
  scriptSetupVisitor.CallExpression = node => {
    const isMacroCandidate = candidateMacro && isInScriptSetup(node) && node.callee.type === "Identifier";
    const macro = isMacroCandidate
      ? macros.find(
          ({ name, isMacroNode = (candidate, call) => candidate === call }) =>
            node.callee.name === name && isMacroNode(candidateMacro, node)
        )
      : undefined;
    if (macro) {
      const param = (macro.buildParam ?? emptyParam)(context, node);
      callVisitor(macro.enter)(node, param);
      params.set(node, {
        macro,
        param
      });
    }

    callVisitor("CallExpression")(node);
  };
  scriptSetupVisitor["CallExpression:exit"] = node => {
    callVisitor("CallExpression:exit")(node);
    const entry = params.get(node);
    if (!entry) {
      return;
    }

    callVisitor(entry.macro.exit)(node, entry.param);
    params.delete(node);
  };
}

/**
 * Runs `visitor` only inside `<script setup>`, adding the compiler macro events (`onDefinePropsEnter`, ...). Only
 * the macros with a `buildParam` pass a parameter (props, emits, slots, model); the others pass `undefined`.
 */
export function defineScriptSetupVisitor({ context, visitor }) {
  const scriptSetup = getScriptSetupElement(context);
  if (scriptSetup === null) {
    return {};
  }

  const [start, end] = scriptSetup.range;
  function isInScriptSetup(node) {
    return start <= node.range[0] && node.range[1] <= end;
  }

  function callVisitor(key) {
    return (node, ...args) => {
      const isVisited = visitor[key] && (node.type === "Program" || isInScriptSetup(node));
      if (isVisited) {
        visitor[key](node, ...args);
      }
    };
  }

  const scriptSetupVisitor = {};
  for (const key of Object.keys(visitor)) {
    scriptSetupVisitor[key] = node => callVisitor(key)(node);
  }

  const macros = MACROS.filter(macro => visitor[macro.enter] || visitor[macro.exit]);
  if (macros.length > 0) {
    addMacroListeners({
      context,
      scriptSetupVisitor,
      macros,
      callVisitor,
      isInScriptSetup
    });
  }

  return scriptSetupVisitor;
}
