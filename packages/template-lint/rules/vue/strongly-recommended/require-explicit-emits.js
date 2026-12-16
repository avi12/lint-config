import {
  isClosingBraceToken,
  isOpeningBraceToken,
  isOpeningBracketToken
} from "#template-lint/src/support/eslint-utils/token-predicates.js";
import {
  findProperty,
  findVariable,
  getStaticPropertyName,
  getStringLiteralValue,
  isProperty,
  isStringLiteral,
  isThis,
  skipChainExpression
} from "#template-lint/src/support/vue/ast/ast.js";
import { capitalize } from "#template-lint/src/support/vue/ast/casing.js";
import {
  getComponentEmitsFromOptions,
  getComponentPropsFromOptions
} from "#template-lint/src/support/vue/component/component-definitions.js";
import { findAssignmentProperty } from "#template-lint/src/support/vue/component/component-options.js";
import {
  compositingVisitors,
  defineTemplateBodyVisitor,
  defineVueVisitor,
  isScriptSetup
} from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const FIX_EMITS_AFTER_OPTIONS = new Set([
  "setup",
  "data",
  "computed",
  "watch",
  "methods",
  "template",
  "render",
  "renderError",
  "beforeCreate",
  "created",
  "beforeMount",
  "mounted",
  "beforeUpdate",
  "updated",
  "activated",
  "deactivated",
  "beforeUnmount",
  "unmounted",
  "beforeDestroy",
  "destroyed",
  "renderTracked",
  "renderTriggered",
  "errorCaptured"
]);
const EMITS_OPTION_KIND = "`emits` option";
const DEFINE_EMITS_KIND = "`defineEmits`";
const COMPONENT_TYPES = new Set(["mark", "export", "definition"]);

function emitsKindOf(define) {
  return define.type === "ObjectExpression" ? EMITS_OPTION_KIND : DEFINE_EMITS_KIND;
}

function getNameParamNode(node) {
  const [nameLiteralNode] = node.arguments;
  if (!nameLiteralNode || !isStringLiteral(nameLiteralNode)) {
    return null;
  }

  const name = getStringLiteralValue({ node: nameLiteralNode });
  return name === null
    ? null
    : {
        name,
        loc: nameLiteralNode.loc,
        range: nameLiteralNode.range
      };
}

function readReferenceIds(variable) {
  const ids = new Set();
  for (const reference of variable.references) {
    if (reference.isRead()) {
      ids.add(reference.identifier);
    }
  }

  return ids;
}

function addOptionSuggestion({ lastEmit, name, emitsKind }) {
  return {
    messageId: "addOneOption",
    data: {
      name,
      emitsKind
    },
    fix(fixer) {
      if (lastEmit.type === "array") {
        return fixer.insertTextAfter(lastEmit.node, `, '${name}'`);
      }

      return lastEmit.type === "object" ? fixer.insertTextAfter(lastEmit.node, `, '${name}': null`) : null;
    }
  };
}

function existingOptionSuggestions({ emitsOption, name, emitsKind, sourceCode }) {
  const { value } = emitsOption;
  const data = {
    name,
    emitsKind
  };
  if (value.type === "ArrayExpression") {
    const leftBracket = sourceCode.getFirstToken(value, isOpeningBracketToken);
    return [
      {
        messageId: "addOneOption",
        data,
        fix: fixer => fixer.insertTextAfter(leftBracket, `'${name}'${value.elements.length > 0 ? "," : ""}`)
      }
    ];
  }

  if (value.type === "ObjectExpression") {
    const leftBrace = sourceCode.getFirstToken(value, isOpeningBraceToken);
    return [
      {
        messageId: "addOneOption",
        data,
        fix: fixer => fixer.insertTextAfter(leftBrace, `'${name}': null${value.properties.length > 0 ? "," : ""}`)
      }
    ];
  }

  return [];
}

function newOptionSuggestion({ object, propertyNodes, emitsText, sourceCode }) {
  const afterOptionNode = propertyNodes.find(property =>
    FIX_EMITS_AFTER_OPTIONS.has(getStaticPropertyName(property) || "")
  );
  return fixer => {
    if (afterOptionNode) {
      return fixer.insertTextAfter(sourceCode.getTokenBefore(afterOptionNode), `\nemits: ${emitsText},`);
    }

    const lastPropertyNode = object.properties.at(-1);
    if (lastPropertyNode) {
      return fixer.insertTextAfter(propertyNodes.at(-1) || lastPropertyNode, `,\nemits: ${emitsText}`);
    }

    const leftBrace = sourceCode.getFirstToken(object, isOpeningBraceToken);
    const rightBrace = sourceCode.getLastToken(object, isClosingBraceToken);
    const isMultiline = leftBrace.loc.end.line < rightBrace.loc.start.line;
    return fixer.insertTextAfter(leftBrace, `\nemits: ${emitsText}${isMultiline ? "" : "\n"}`);
  };
}

function buildSuggest({ define, emits, name, sourceCode }) {
  const emitsKind = emitsKindOf(define);
  const lastEmit = emits.filter(emit => emit.type === "array" || emit.type === "object").at(-1);
  if (lastEmit) {
    return [
      addOptionSuggestion({
        lastEmit,
        name,
        emitsKind
      })
    ];
  }

  if (define.type !== "ObjectExpression") {
    return [];
  }

  const propertyNodes = define.properties.filter(isProperty);
  const emitsOption = propertyNodes.find(property => getStaticPropertyName(property) === "emits");
  if (emitsOption) {
    return existingOptionSuggestions({
      emitsOption,
      name,
      emitsKind,
      sourceCode
    });
  }

  const data = {
    name,
    emitsKind
  };
  return [
    {
      messageId: "addArrayEmitsOption",
      data,
      fix: newOptionSuggestion({
        object: define,
        propertyNodes,
        emitsText: `['${name}']`,
        sourceCode
      })
    },
    {
      messageId: "addObjectEmitsOption",
      data,
      fix: newOptionSuggestion({
        object: define,
        propertyNodes,
        emitsText: `{'${name}': null}`,
        sourceCode
      })
    }
  ];
}

/** eslint-plugin-vue's `vue/require-explicit-emits` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "require `emits` option with name triggered by `$emit()`",
      categories: ["vue3-strongly-recommended"],
      url: "https://eslint.vuejs.org/rules/require-explicit-emits.html"
    },
    fixable: null,
    hasSuggestions: true,
    schema: [
      {
        type: "object",
        properties: {
          allowProps: {
            type: "boolean"
          },
          ignoreMixins: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      missing: 'The "{{name}}" event has been triggered but not declared on {{emitsKind}}.',
      addOneOption: 'Add the "{{name}}" to {{emitsKind}}.',
      addArrayEmitsOption: 'Add the {{emitsKind}} with array syntax and define "{{name}}" event.',
      addObjectEmitsOption: 'Add the {{emitsKind}} with object syntax and define "{{name}}" event.'
    }
  },
  create(context) {
    const options = context.options[0] ?? {};
    const shouldAllowProps = Boolean(options.allowProps);
    const shouldIgnoreMixins = Boolean(options.ignoreMixins);
    const setupContexts = new Map();
    const vueEmitsDeclarations = new Map();
    const vuePropsDeclarations = new Map();
    const modelEventNames = new Set();
    const programNode = context.sourceCode.ast;
    let emitParamName = "";
    let vueTemplateDefineData = isScriptSetup(context)
      ? {
          type: "setup",
          define: programNode,
          emits: [],
          props: []
        }
      : null;

    function verifyEmit({ emits, props, nameWithLoc, vueDefineNode }) {
      const { name } = nameWithLoc;
      const isDeclared =
        modelEventNames.has(name) ||
        emits.some(emit => emit.emitName === name || emit.emitName === null || emit.emitName === undefined);
      if (isDeclared) {
        return;
      }

      const key = `on${capitalize(name)}`;
      const isProp =
        shouldAllowProps &&
        props.some(prop => prop.propName === key || prop.propName === null || prop.propName === undefined);
      if (isProp) {
        return;
      }

      context.report({
        loc: nameWithLoc.loc,
        messageId: "missing",
        data: {
          name,
          emitsKind: emitsKindOf(vueDefineNode)
        },
        suggest: buildSuggest({
          define: vueDefineNode,
          emits,
          name,
          sourceCode: context.sourceCode
        })
      });
    }

    function verifyFor({ vueDefineNode, nameWithLoc }) {
      verifyEmit({
        emits: vueEmitsDeclarations.get(vueDefineNode),
        props: vuePropsDeclarations.get(vueDefineNode) ?? [],
        nameWithLoc,
        vueDefineNode
      });
    }

    function verifySetupContextEmit({ callee, emit, vueDefineNode, nameWithLoc }) {
      const setupContext = setupContexts.get(vueDefineNode);
      if (!setupContext) {
        return;
      }

      const { contextReferenceIds, emitReferenceIds } = setupContext;
      if (callee.type === "Identifier" && emitReferenceIds.has(callee)) {
        verifyFor({
          vueDefineNode,
          nameWithLoc
        });
        return;
      }

      if (emit?.name !== "emit") {
        return;
      }

      const memberObject = skipChainExpression(emit.member.object);
      if (memberObject.type === "Identifier" && contextReferenceIds.has(memberObject)) {
        verifyFor({
          vueDefineNode,
          nameWithLoc
        });
      }
    }

    function emitOf(callee) {
      if (callee.type !== "MemberExpression") {
        return null;
      }

      const name = getStaticPropertyName(callee);
      return name === "emit" || name === "$emit"
        ? {
            name,
            member: callee
          }
        : null;
    }

    const callVisitor = {
      CallExpression(node, info) {
        const callee = skipChainExpression(node.callee);
        const nameWithLoc = getNameParamNode(node);
        if (!nameWithLoc) {
          return;
        }

        const vueDefineNode = info ? info.node : programNode;
        if (!vueEmitsDeclarations.has(vueDefineNode)) {
          return;
        }

        const emit = emitOf(callee);
        verifySetupContextEmit({
          callee,
          emit,
          vueDefineNode,
          nameWithLoc
        });

        if (emit?.name !== "$emit") {
          return;
        }

        if (
          isThis({
            node: skipChainExpression(emit.member.object),
            context
          })
        ) {
          verifyFor({
            vueDefineNode,
            nameWithLoc
          });
        }
      }
    };

    const scriptSetupVisitor = defineScriptSetupVisitor({
      context,
      visitor: {
        onDefineEmitsEnter(node, emits) {
          vueEmitsDeclarations.set(programNode, emits);

          if (vueTemplateDefineData?.type === "setup") {
            vueTemplateDefineData.emits = emits;
            vueTemplateDefineData.defineEmits = node;
          }

          const isAssigned = node.parent?.type === "VariableDeclarator" && node.parent.init === node;
          if (!isAssigned || node.parent.id.type !== "Identifier") {
            return;
          }

          const emitParam = node.parent.id;
          emitParamName = emitParam.name;
          const variable = findVariable({
            context,
            node: emitParam
          });
          if (!variable) {
            return;
          }

          setupContexts.set(programNode, {
            contextReferenceIds: new Set(),
            emitReferenceIds: readReferenceIds(variable)
          });
        },
        onDefineModelEnter(_node, model) {
          modelEventNames.add(`update:${model.name.modelName}`);
        },
        onDefinePropsEnter(_node, props) {
          if (!shouldAllowProps) {
            return;
          }

          vuePropsDeclarations.set(programNode, props);

          if (vueTemplateDefineData?.type === "setup") {
            vueTemplateDefineData.props = props;
          }
        },
        ...callVisitor
      }
    });

    const vueVisitor = defineVueVisitor({
      context,
      visitor: {
        onVueObjectEnter(node) {
          const isIgnoredMixin =
            shouldIgnoreMixins &&
            findProperty({
              node,
              name: "mixins"
            }) !== null;
          if (isIgnoredMixin) {
            return;
          }

          vueEmitsDeclarations.set(node, getComponentEmitsFromOptions(node));

          if (shouldAllowProps) {
            vuePropsDeclarations.set(node, getComponentPropsFromOptions(node));
          }
        },
        onSetupFunctionEnter(node, { node: vueNode }) {
          const contextParam = node.params[1];
          const isReadable =
            contextParam && contextParam.type !== "RestElement" && contextParam.type !== "ArrayPattern";
          if (!isReadable) {
            return;
          }

          let contextReferenceIds = new Set();
          let emitReferenceIds = new Set();
          if (contextParam.type === "ObjectPattern") {
            const emitProperty = findAssignmentProperty({
              pattern: contextParam,
              name: "emit"
            });
            if (!emitProperty) {
              return;
            }

            const emitParam = emitProperty.value;
            const variable =
              emitParam.type === "Identifier"
                ? findVariable({
                    context,
                    node: emitParam
                  })
                : null;
            if (!variable) {
              return;
            }

            emitReferenceIds = readReferenceIds(variable);
          } else if (contextParam.type === "Identifier") {
            const variable = findVariable({
              context,
              node: contextParam
            });
            if (!variable) {
              return;
            }

            contextReferenceIds = readReferenceIds(variable);
          }

          setupContexts.set(vueNode, {
            contextReferenceIds,
            emitReferenceIds
          });
        },
        ...callVisitor,
        onVueObjectExit(node, { type }) {
          const emits = vueEmitsDeclarations.get(node);
          const isTemplateOwner =
            emits &&
            (!vueTemplateDefineData ||
              (vueTemplateDefineData.type !== "export" && vueTemplateDefineData.type !== "setup")) &&
            COMPONENT_TYPES.has(type);
          if (isTemplateOwner) {
            vueTemplateDefineData = {
              type,
              define: node,
              emits,
              props: vuePropsDeclarations.get(node) ?? []
            };
          }

          setupContexts.delete(node);
          vueEmitsDeclarations.delete(node);
          vuePropsDeclarations.delete(node);
        }
      }
    });

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        CallExpression(node) {
          const callee = skipChainExpression(node.callee);
          const nameWithLoc = getNameParamNode(node);
          if (!nameWithLoc || !vueTemplateDefineData) {
            return;
          }

          const isEmitCall = callee.type === "Identifier" && (callee.name === "$emit" || callee.name === emitParamName);
          if (isEmitCall) {
            verifyEmit({
              emits: vueTemplateDefineData.emits,
              props: vueTemplateDefineData.props,
              nameWithLoc,
              vueDefineNode: vueTemplateDefineData.define
            });
          }
        }
      },
      scriptVisitor: compositingVisitors(scriptSetupVisitor, vueVisitor)
    });
  }
};
