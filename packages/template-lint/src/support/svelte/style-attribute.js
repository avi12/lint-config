import { Input } from "postcss";
import SafeParser from "postcss-safe-parser/lib/safe-parser.js";
import tokenize from "postcss/lib/tokenize";

const TokenField = Object.freeze({
  TYPE: 0,
  TEXT: 1,
  START: 2,
  END: 3
});

/** postcss's tokenizer, folding a `{...}` mustache into one word token so the CSS parser survives interpolations */
function templateTokenize(...parameters) {
  const tokenizer = tokenize(...parameters);
  function nextToken(...nextParameters) {
    const returned = [];
    let token = tokenizer.nextToken(...nextParameters);
    let lastPosition;
    let depth = 0;
    for (; token; token = tokenizer.nextToken(...nextParameters)) {
      if (token[TokenField.TYPE] === "{") {
        depth++;
      } else if (token[TokenField.TYPE] === "}") {
        depth--;
      }

      if (depth || returned.length) {
        lastPosition = token[TokenField.END] || token[TokenField.START] || lastPosition;
        returned.push(token);
      }

      if (!depth) {
        break;
      }
    }

    if (returned.length) {
      token = [
        "word",
        returned.map(part => part[TokenField.TEXT]).join(""),
        returned[0][TokenField.START],
        lastPosition
      ];
    }

    return token;
  }

  return {
    ...tokenizer,
    nextToken
  };
}

class TemplateSafeParser extends SafeParser {
  createTokenizer() {
    this.tokenizer = templateTokenize(this.input, { ignoreErrors: true });
  }
}

function safeParseCss(css) {
  try {
    const parser = new TemplateSafeParser(new Input(css));
    parser.parse();
    return parser.root;
  } catch {
    return null;
  }
}

class IgnoreError extends Error {}

function isStringLiteral(node) {
  return node.type === "Literal" && typeof node.value === "string";
}

function toLoc({ range, scope }) {
  const { sourceCode } = scope.context;
  return {
    start: sourceCode.getLocFromIndex(range[0]),
    end: sourceCode.getLocFromIndex(range[1])
  };
}

function convertRange({ node, scope }) {
  return [scope.startOffset + node.source.start.offset, scope.startOffset + node.source.end.offset];
}

function convertDeclaration({ node, range, scope }) {
  const propertyRange = [range[0], range[0] + node.prop.length];
  const valueStart = propertyRange[1] + (node.raws.between || "").length;
  const valueRange = [valueStart, valueStart + (node.raws.value?.value || node.value).length];
  const prop = {
    name: node.prop,
    range: propertyRange,
    get loc() {
      return toLoc({
        range: propertyRange,
        scope
      });
    },
    interpolations: []
  };
  const value = {
    value: node.value,
    range: valueRange,
    get loc() {
      return toLoc({
        range: valueRange,
        scope
      });
    },
    interpolations: []
  };
  const unknownInterpolations = [];
  return {
    type: "decl",
    prop,
    value,
    important: node.important,
    range,
    get loc() {
      return toLoc({
        range,
        scope
      });
    },
    addInterpolation(tagOrExpression) {
      const [index] = tagOrExpression.range;
      const isInProperty = prop.range[0] <= index && index < prop.range[1];
      if (isInProperty) {
        prop.interpolations.push(tagOrExpression);
        return;
      }

      const isInValue = value.range[0] <= index && index < value.range[1];
      if (isInValue) {
        value.interpolations.push(tagOrExpression);
        return;
      }

      unknownInterpolations.push(tagOrExpression);
    },
    unknownInterpolations
  };
}

function convertChild({ node, scope }) {
  const range = convertRange({
    node,
    scope
  });
  if (node.type === "decl") {
    return convertDeclaration({
      node,
      range,
      scope
    });
  }

  if (node.type !== "comment") {
    return null;
  }

  return {
    type: "comment",
    range,
    get loc() {
      return toLoc({
        range,
        scope
      });
    },
    addInterpolation() {
      throw new IgnoreError();
    }
  };
}

function* extractExpressions(node) {
  if (node.type === "SvelteMustacheTag") {
    yield* extractExpressions(node.expression);
  } else if (isStringLiteral(node) || node.type === "TemplateLiteral") {
    yield node;
  } else if (node.type === "ConditionalExpression") {
    yield* extractExpressions(node.consequent);
    yield* extractExpressions(node.alternate);
  } else if (node.type === "LogicalExpression") {
    yield* extractExpressions(node.left);
    yield* extractExpressions(node.right);
  }
}

function buildInline({ tagOrExpression, getRange, scope }) {
  const inlineStyles = new Map();
  let range = null;
  function getRangeForInline() {
    range ??= getRange(tagOrExpression);
    return range;
  }

  function getInlineStyle(node) {
    if (node.type === "SvelteMustacheTag") {
      return getInlineStyle(node.expression);
    }

    if (inlineStyles.has(node)) {
      return inlineStyles.get(node) || null;
    }

    inlineStyles.set(node, null);
    const isTemplate = node.type === "TemplateLiteral";
    const isCssString = isStringLiteral(node) || isTemplate;
    if (!isCssString) {
      return null;
    }

    const root = safeParseCss(scope.context.sourceCode.getText(node).slice(1, -1));
    if (!root) {
      return null;
    }

    const innerScope = {
      ...scope,
      startOffset: node.range[0] + 1
    };
    const converted = isTemplate
      ? convertRoot({
          root,
          interpolations: [...node.expressions],
          getRange(expression) {
            const index = node.expressions.indexOf(expression);
            return [node.quasis[index].range[1] - 2, node.quasis[index + 1].range[0] + 1];
          },
          scope: innerScope
        })
      : convertRoot({
          root,
          interpolations: [],
          getRange: () => [0, 0],
          scope: innerScope
        });
    inlineStyles.set(node, converted);
    return converted;
  }

  return {
    type: "inline",
    node: tagOrExpression,
    get range() {
      return getRangeForInline();
    },
    get loc() {
      return toLoc({
        range: getRangeForInline(),
        scope
      });
    },
    getInlineStyle,
    getAllInlineStyles() {
      const allInlineStyles = new Map();
      for (const node of extractExpressions(tagOrExpression)) {
        const style = getInlineStyle(node);
        if (style) {
          allInlineStyles.set(node, style);
        }
      }

      return allInlineStyles;
    }
  };
}

/** Adds the interpolations that fall inside `converted`; false when one cannot be placed and the root is unusable */
function placeInterpolations({ converted, interpolations, nodes, toInline }) {
  while (interpolations[0]) {
    const [tagOrExpression] = interpolations;
    if (tagOrExpression.range[1] <= converted.range[0]) {
      nodes.push(toInline(tagOrExpression));
      interpolations.shift();
      continue;
    }

    if (tagOrExpression.range[0] >= converted.range[1]) {
      break;
    }

    try {
      converted.addInterpolation(tagOrExpression);
    } catch (error) {
      if (error instanceof IgnoreError) {
        return false;
      }

      throw error;
    }

    interpolations.shift();
  }

  return true;
}

function convertRoot({ root, interpolations, getRange, scope }) {
  const nodes = [];
  function toInline(tagOrExpression) {
    return buildInline({
      tagOrExpression,
      getRange,
      scope
    });
  }

  for (const child of root.nodes) {
    const converted = convertChild({
      node: child,
      scope
    });
    if (!converted) {
      return null;
    }

    if (
      !placeInterpolations({
        converted,
        interpolations,
        nodes,
        toInline
      })
    ) {
      return null;
    }

    nodes.push(converted);
  }

  nodes.push(...interpolations.map(toInline));
  return {
    type: "root",
    nodes
  };
}

const cache = new WeakMap();

/** A `style` attribute's value parsed as CSS declarations with source locations, or null when it cannot be */
export function parseStyleAttributeValue({ node, context }) {
  if (cache.has(node)) {
    return cache.get(node) || null;
  }

  cache.set(node, null);

  if (!node.value?.length) {
    return null;
  }

  const { sourceCode } = context;
  const root = safeParseCss(node.value.map(value => sourceCode.getText(value)).join(""));
  if (!root) {
    return root;
  }

  const converted = convertRoot({
    root,
    interpolations: node.value.filter(value => value.type === "SvelteMustacheTag"),
    getRange: tagOrExpression => tagOrExpression.range,
    scope: {
      startOffset: node.value[0].range[0],
      value: node.value,
      context
    }
  });
  cache.set(node, converted);
  return converted;
}

function* iterateStyleDeclarationSetsFromRoot(root) {
  for (const child of root.nodes) {
    if (child.type === "decl") {
      yield {
        decls: [
          {
            prop: child.prop.name,
            get loc() {
              return child.prop.loc;
            }
          }
        ]
      };
    } else if (child.type === "inline") {
      const decls = [...child.getAllInlineStyles().values()].flatMap(inlineRoot =>
        [...iterateStyleDeclarationSetsFromRoot(inlineRoot)].flatMap(set => set.decls)
      );
      yield { decls };
    }
  }
}

/**
 * Each `style:` directive and `style` attribute's declarations on a start tag, as sets in source order
 * @yields {{ decls: Array<{ prop: string, loc: object }> }} The declarations one directive or attribute part sets
 */
export function* iterateStyleDeclarationSets({ attributes, context }) {
  for (const attribute of attributes) {
    if (attribute.type === "SvelteStyleDirective") {
      yield {
        decls: [
          {
            prop: attribute.key.name.name,
            loc: attribute.key.name.loc
          }
        ]
      };
      continue;
    }

    const isStyleAttribute = attribute.type === "SvelteAttribute" && attribute.key.name === "style";
    if (!isStyleAttribute) {
      continue;
    }

    const root = parseStyleAttributeValue({
      node: attribute,
      context
    });
    if (root) {
      yield* iterateStyleDeclarationSetsFromRoot(root);
    }
  }
}
