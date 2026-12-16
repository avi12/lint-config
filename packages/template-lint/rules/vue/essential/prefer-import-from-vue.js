import { VUE3_EXPORT_NAMES } from "#template-lint/src/support/vue/data/vue3-export-names.js";

const TARGET_AT_VUE_MODULES = new Set(["@vue/runtime-dom", "@vue/runtime-core", "@vue/reactivity", "@vue/shared"]);
const DECLARATION_FILE = ".d.ts";

function specifierName(specifier) {
  switch (specifier.type) {
    case "ImportDefaultSpecifier": {
      return "default";
    }

    case "ImportSpecifier": {
      return specifier.imported.name;
    }

    default: {
      return null;
    }
  }
}

/** eslint-plugin-vue's `vue/prefer-import-from-vue` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce import from 'vue' instead of import from '@vue/*'"
    },
    fixable: "code",
    schema: [],
    messages: {
      importedAtVue: "Import from 'vue' instead of '{{source}}'."
    }
  },
  create(context) {
    function verifySource({ source, isFixable, names }) {
      const isTarget = TARGET_AT_VUE_MODULES.has(source.value);
      const isOnlyNonVueNames = names.length > 0 && names.every(name => !VUE3_EXPORT_NAMES.has(name));
      if (!isTarget || isOnlyNonVueNames) {
        return;
      }

      context.report({
        node: source,
        messageId: "importedAtVue",
        data: {
          source: source.value
        },
        fix: isFixable() ? fixer => fixer.replaceTextRange([source.range[0] + 1, source.range[1] - 1], "vue") : null
      });
    }

    return {
      ImportDeclaration(node) {
        const isBareDeclarationImport = node.specifiers.length === 0 && context.filename.endsWith(DECLARATION_FILE);
        if (isBareDeclarationImport) {
          return;
        }

        const isAllNamed = node.specifiers.every(specifier => specifier.type === "ImportSpecifier");
        verifySource({
          source: node.source,
          isFixable: () =>
            node.specifiers.every(specifier => {
              const name = specifierName(specifier);
              return name !== null && VUE3_EXPORT_NAMES.has(name);
            }),
          names: isAllNamed ? node.specifiers.map(specifier => specifier.imported.name) : []
        });
      },
      ExportNamedDeclaration(node) {
        if (!node.source) {
          return;
        }

        verifySource({
          source: node.source,
          isFixable: () => node.specifiers.every(specifier => VUE3_EXPORT_NAMES.has(specifier.local.name)),
          names: node.specifiers.map(specifier => specifier.local.name)
        });
      },
      ExportAllDeclaration(node) {
        verifySource({
          source: node.source,
          isFixable: () => false,
          names: []
        });
      }
    };
  }
};
