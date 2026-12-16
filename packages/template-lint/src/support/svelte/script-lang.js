import { findAttribute } from "./ast-utils.js";

/** The attribute's value when every part of it is literal text, otherwise null */
export function getStaticAttributeValue(node) {
  let text = "";
  for (const value of node.value) {
    if (value.type !== "SvelteLiteral") {
      return null;
    }

    text += value.value;
  }

  return text;
}

/** The static `lang` attribute of a `<script>` or `<style>` element */
export function getLangValue(node) {
  const langAttribute = findAttribute({
    node,
    name: "lang"
  });
  return langAttribute && getStaticAttributeValue(langAttribute);
}

/** Whether a `lang` value names TypeScript */
export function isTypeScriptLang(lang) {
  const normalized = lang?.toLowerCase();
  return normalized === "ts" || normalized === "typescript";
}
