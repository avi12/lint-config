import { getAttribute, isVElement } from "#template-lint/src/support/vue/ast/ast.js";
import { compositingVisitors, defineDocumentVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const DEFAULT_LANGUAGES = {
  template: ["html"],
  style: ["css"],
  script: ["js", "javascript"]
};
const DEFAULT_OPTIONS = {
  script: {
    allowNoLang: true
  },
  template: {
    allowNoLang: true
  },
  style: {
    allowNoLang: true
  }
};

function getAllowsLangPhrase(lang) {
  const langs = [...lang].map(name => `'${name}'`);
  return langs.length === 1 ? langs[0] : `${langs.slice(0, -1).join(", ")}, and ${langs.at(-1)}`;
}

function toLanguageSet(lang) {
  if (Array.isArray(lang)) {
    return new Set(lang);
  }

  return typeof lang === "string" ? new Set([lang]) : new Set();
}

function normalizeOption({ blockName, option }) {
  const lang = toLanguageSet(option.lang);
  let hasDefault = false;
  for (const defaultLanguage of DEFAULT_LANGUAGES[blockName] ?? []) {
    if (lang.delete(defaultLanguage)) {
      hasDefault = true;
    }
  }

  const isRequired = option.required === true;
  return {
    lang,
    isNoLangAllowed: lang.size === 0 || hasDefault || Boolean(option.allowNoLang),
    isRequired
  };
}

function normalizeOptions(options) {
  const normalized = {};
  for (const [blockName, value] of Object.entries(options)) {
    if (value) {
      normalized[blockName] = normalizeOption({
        blockName,
        option: value
      });
    }
  }

  return normalized;
}

function messageIdFor({ option, tag, value }) {
  if (!option.isNoLangAllowed) {
    return "expected";
  }

  if (option.lang.size > 0) {
    return "useOrNot";
  }

  return (DEFAULT_LANGUAGES[tag] ?? []).includes(value) ? "unexpectedDefault" : "unexpected";
}

/** eslint-plugin-vue's `vue/block-lang`: the `lang` each SFC block may use */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow use other than available `lang`"
    },
    schema: [
      {
        type: "object",
        patternProperties: {
          "^(?:\\S+)$": {
            oneOf: [
              {
                type: "object",
                properties: {
                  lang: {
                    oneOf: [
                      { type: "string" },
                      {
                        type: "array",
                        items: {
                          type: "string"
                        },
                        uniqueItems: true
                      }
                    ]
                  },
                  allowNoLang: {
                    type: "boolean"
                  },
                  required: {
                    type: "boolean"
                  }
                },
                additionalProperties: false
              }
            ]
          }
        },
        minProperties: 1,
        additionalProperties: false
      }
    ],
    messages: {
      expected: "Only {{allows}} can be used for the 'lang' attribute of '<{{tag}}>'.",
      missing: "The 'lang' attribute of '<{{tag}}>' is missing.",
      missingBlock: "The '<{{tag}}>' block is missing.",
      unexpected: "Do not specify the 'lang' attribute of '<{{tag}}>'.",
      useOrNot:
        "Only {{allows}} can be used for the 'lang' attribute of '<{{tag}}>'. Or, not specifying the 'lang' attribute is allowed.",
      unexpectedDefault: "Do not explicitly specify the default language for the 'lang' attribute of '<{{tag}}>'."
    }
  },
  create(context) {
    const options = normalizeOptions(context.options[0] || DEFAULT_OPTIONS);
    if (Object.keys(options).length === 0) {
      return {};
    }

    function verify(element) {
      const tag = element.name;
      const option = options[tag];
      if (!option) {
        return;
      }

      const lang = getAttribute({
        node: element,
        name: "lang"
      });
      if (!lang?.value) {
        if (!option.isNoLangAllowed) {
          context.report({
            node: element.startTag,
            messageId: "missing",
            data: {
              tag
            }
          });
        }

        return;
      }

      if (option.lang.has(lang.value.value)) {
        return;
      }

      context.report({
        node: lang,
        messageId: messageIdFor({
          option,
          tag,
          value: lang.value.value
        }),
        data: {
          tag,
          allows: getAllowsLangPhrase(option.lang)
        }
      });
    }

    function verifyMissingBlocks() {
      const documentFragment = context.sourceCode.parserServices.getDocumentFragment?.();
      if (!documentFragment) {
        return;
      }

      const existingBlocks = new Set(documentFragment.children.filter(isVElement).map(element => element.name));
      for (const [tag, option] of Object.entries(options)) {
        const isMissing = option.isRequired && !existingBlocks.has(tag);
        if (isMissing) {
          context.report({
            loc: {
              line: 1,
              column: 0
            },
            messageId: "missingBlock",
            data: {
              tag
            }
          });
        }
      }
    }

    return compositingVisitors(
      defineDocumentVisitor({
        context,
        documentVisitor: {
          "VDocumentFragment > VElement": verify
        }
      }),
      {
        Program: verifyMissingBlocks
      }
    );
  }
};
