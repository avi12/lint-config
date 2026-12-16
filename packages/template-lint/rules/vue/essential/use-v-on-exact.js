import { isCustomComponent } from "#template-lint/src/support/vue/template/elements.js";
import { getDirectives } from "#template-lint/src/support/vue/template/template-attributes.js";

const SYSTEM_MODIFIERS = new Set(["ctrl", "shift", "alt", "meta"]);
const GLOBAL_MODIFIERS = new Set(["stop", "prevent", "capture", "self", "once", "passive", "native"]);
const KEYBOARD_EVENTS = new Set(["keydown", "keypress", "keyup"]);

function getEventDirectives({ startTag, sourceCode }) {
  return getDirectives({
    node: startTag,
    name: "on"
  }).map(attribute => ({
    name: attribute.key.argument ? sourceCode.getText(attribute.key.argument) : "",
    node: attribute.key,
    modifiers: attribute.key.modifiers.map(modifier => modifier.name),
    hasHandler: Boolean(attribute.value)
  }));
}

function isSystemModifier(modifier) {
  return SYSTEM_MODIFIERS.has(modifier);
}

function isKeyModifier(modifier) {
  return !GLOBAL_MODIFIERS.has(modifier) && !SYSTEM_MODIFIERS.has(modifier);
}

function isGlobalOnlyKeyboardStopEvent(event) {
  return (
    KEYBOARD_EVENTS.has(event.name) &&
    event.modifiers.includes("stop") &&
    !event.hasHandler &&
    event.modifiers.every(modifier => GLOBAL_MODIFIERS.has(modifier))
  );
}

function groupEvents(events) {
  const grouped = new Map();
  for (const event of events) {
    const group = grouped.get(event.name) ?? [];
    group.push(event);
    grouped.set(event.name, group);
  }

  return grouped;
}

function modifiersString({ modifiers, predicate }) {
  return modifiers
    .filter(predicate)
    .toSorted((first, second) => first.localeCompare(second))
    .join(",");
}

function hasConflictedModifiers({ baseEvent, event }) {
  const isExempt =
    event.node === baseEvent.node ||
    event.modifiers.includes("exact") ||
    (baseEvent.modifiers.includes("exact") && isGlobalOnlyKeyboardStopEvent(event));
  if (isExempt) {
    return false;
  }

  const eventKeyModifiers = modifiersString({
    modifiers: event.modifiers,
    predicate: isKeyModifier
  });
  const baseEventKeyModifiers = modifiersString({
    modifiers: baseEvent.modifiers,
    predicate: isKeyModifier
  });
  if (eventKeyModifiers && baseEventKeyModifiers && eventKeyModifiers !== baseEventKeyModifiers) {
    return false;
  }

  const eventSystemModifiers = modifiersString({
    modifiers: event.modifiers,
    predicate: isSystemModifier
  });
  const baseEventSystemModifiers = modifiersString({
    modifiers: baseEvent.modifiers,
    predicate: isSystemModifier
  });
  return (
    baseEvent.modifiers.length > 0 &&
    baseEventSystemModifiers !== eventSystemModifiers &&
    baseEventSystemModifiers.includes(eventSystemModifiers)
  );
}

function findConflictedEvents(events) {
  const conflictedEvents = [];
  for (const baseEvent of events) {
    const conflicts = events
      .filter(event => !conflictedEvents.includes(event))
      .filter(event =>
        hasConflictedModifiers({
          baseEvent,
          event
        })
      );
    conflictedEvents.push(...conflicts);
  }

  return conflictedEvents;
}

/** eslint-plugin-vue's `vue/use-v-on-exact` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce usage of `exact` modifier on `v-on`",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/use-v-on-exact.html"
    },
    fixable: null,
    schema: [],
    messages: {
      considerExact: "Consider to use '.exact' modifier."
    }
  },
  create(context) {
    const { sourceCode } = context;
    return sourceCode.parserServices.defineTemplateBodyVisitor({
      VStartTag(node) {
        if (node.attributes.length === 0) {
          return;
        }

        const allEvents = getEventDirectives({
          startTag: node,
          sourceCode
        });
        const events = isCustomComponent({ node: node.parent })
          ? allEvents.filter(event => event.modifiers.includes("native"))
          : allEvents;
        for (const eventsInGroup of groupEvents(events).values()) {
          const hasSystemModifier = eventsInGroup.some(event => event.modifiers.some(isSystemModifier));
          if (!hasSystemModifier) {
            continue;
          }

          for (const event of findConflictedEvents(eventsInGroup)) {
            context.report({
              node: event.node,
              loc: event.node.loc,
              messageId: "considerExact"
            });
          }
        }
      }
    });
  }
};
