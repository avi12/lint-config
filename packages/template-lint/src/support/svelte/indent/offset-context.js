import { isNotWhitespace } from "#template-lint/src/support/svelte/indent/ast.js";
import { getFirstAndLastTokens, isBeginningOfLine } from "#template-lint/src/support/svelte/indent/commons.js";

/** Kinds of offset data */
const OffsetDataType = Object.freeze({
  NORMAL: 0,
  ALIGN: 1,
  START: 2
});

export class OffsetContext {
  constructor(arg) {
    this.offsets = new Map();
    this.ignoreRanges = new Map();
    this.sourceCode = arg.sourceCode;
    this.options = arg.options;
  }
  /** Set offset to the given index */
  setOffsetIndex({ index, offset, base }) {
    if (index === base) {
      return;
    }

    this.offsets.set(index, {
      type: OffsetDataType.NORMAL,
      base,
      offset
    });
  }
  /** Set align indent to the given index */
  setAlignIndent({ index, alignIndent, base }) {
    if (index === base) {
      return;
    }

    this.offsets.set(index, {
      type: OffsetDataType.ALIGN,
      base,
      alignIndent
    });
  }
  /** Set offset to the given tokens */
  setOffsetToken({ token, offset, baseToken }) {
    if (!token) {
      return;
    }

    if (Array.isArray(token)) {
      for (const item of token) {
        this.setOffsetToken({
          token: item,
          offset,
          baseToken
        });
      }
      return;
    }

    this.setOffsetIndex({
      index: token.range[0],
      offset,
      base: baseToken.range[0]
    });
  }
  /** Copy offset to the given index from srcIndex */
  copyOffset({ index, srcIndex }) {
    const offsetData = this.offsets.get(srcIndex);
    if (!offsetData) {
      return;
    }

    if (offsetData.type === OffsetDataType.START) {
      this.setStartOffsetIndex({
        index,
        offset: offsetData.offset
      });
    } else if (offsetData.type === OffsetDataType.ALIGN) {
      this.setAlignIndent({
        index,
        alignIndent: offsetData.alignIndent,
        base: offsetData.base
      });
    } else {
      this.setOffsetIndex({
        index,
        offset: offsetData.offset,
        base: offsetData.base
      });
    }
  }
  /** Set start offset to the given index */
  setStartOffsetIndex({ index, offset }) {
    this.offsets.set(index, {
      type: OffsetDataType.START,
      offset
    });
  }
  /** Set start offset to the given token */
  setStartOffsetToken({ token, offset }) {
    if (!token) {
      return;
    }

    if (Array.isArray(token)) {
      for (const item of token) {
        this.setStartOffsetToken({
          token: item,
          offset
        });
      }
      return;
    }

    this.setStartOffsetIndex({
      index: token.range[0],
      offset
    });
  }
  setOffsetElementList({ nodes, baseNodeOrToken, lastNodeOrToken, offset, align }) {
    let setIndent = (token, baseToken) =>
      this.setOffsetToken({
        token,
        offset,
        baseToken
      });
    const firstElement = nodes.find(Boolean);
    const shouldAlign =
      align &&
      firstElement &&
      !isBeginningOfLine({
        sourceCode: this.sourceCode,
        node: firstElement
      });
    if (shouldAlign) {
      const startLoc = firstElement.loc.start;
      const alignIndent = startLoc.column - /^\s*/u.exec(this.sourceCode.lines[startLoc.line - 1])[0].length;
      setIndent = (token, baseToken) =>
        this.setAlignIndent({
          index: token.range[0],
          alignIndent,
          base: baseToken.range[0]
        });
    }

    this._setOffsetElementList({
      nodes,
      baseNodeOrToken,
      lastNodeOrToken,
      setIndent
    });
  }
  _setOffsetElementList({ nodes, baseNodeOrToken, lastNodeOrToken, setIndent }) {
    const baseToken = this.sourceCode.getFirstToken(baseNodeOrToken);
    let prevToken = this.sourceCode.getLastToken(baseNodeOrToken);
    for (const node of nodes) {
      if (node == null) {
        continue;
      }

      const elementTokens = getFirstAndLastTokens({
        sourceCode: this.sourceCode,
        node,
        borderOffset: prevToken.range[1]
      });
      let between = prevToken;
      while (
        (between = this.sourceCode.getTokenAfter(between, {
          includeComments: true,
          filter: isNotWhitespace
        })) != null &&
        between.range[1] <= elementTokens.firstToken.range[0]
      ) {
        setIndent(between, baseToken);
      }
      setIndent(elementTokens.firstToken, baseToken);
      prevToken = elementTokens.lastToken;
    }

    if (lastNodeOrToken) {
      const lastToken = this.sourceCode.getFirstToken(lastNodeOrToken);
      let between = prevToken;
      while (
        (between = this.sourceCode.getTokenAfter(between, {
          includeComments: true,
          filter: isNotWhitespace
        })) != null &&
        between.range[1] <= lastToken.range[0]
      ) {
        setIndent(between, baseToken);
      }
      this.setOffsetToken({
        token: lastToken,
        offset: 0,
        baseToken
      });
    }
  }
  /** Ignore range of the given node */
  ignore(node) {
    const range = node.range;
    const existingEnd = this.ignoreRanges.get(range[0]) ?? 0;
    this.ignoreRanges.set(range[0], Math.max(existingEnd, range[1]));
  }
  getOffsetCalculator() {
    return new OffsetCalculator({
      offsets: this.offsets,
      options: this.options,
      ignoreRanges: [...this.ignoreRanges]
    });
  }
}
export class OffsetCalculator {
  constructor(arg) {
    this.offsets = arg.offsets;
    this.options = arg.options;
    this.ignoreRanges = arg.ignoreRanges;
  }
  /** Calculate correct indentation of the given index */
  getExpectedIndentFromIndex(index) {
    const offsetInfo = this.offsets.get(index);
    if (offsetInfo == null) {
      return null;
    }

    if (offsetInfo.expectedIndent != null) {
      return offsetInfo.expectedIndent;
    }

    if (offsetInfo.type === OffsetDataType.START) {
      return offsetInfo.offset * this.options.indentSize;
    }

    const baseIndent = this.getExpectedIndentFromIndex(offsetInfo.base);
    if (baseIndent == null) {
      return null;
    }

    if (offsetInfo.type === OffsetDataType.ALIGN) {
      return baseIndent + offsetInfo.alignIndent;
    }

    return baseIndent + offsetInfo.offset * this.options.indentSize;
  }
  /** Calculate correct indentation of the given token */
  getExpectedIndentFromToken(token) {
    return this.getExpectedIndentFromIndex(token.range[0]);
  }
  /** Calculate correct indentation of the line of the given tokens */
  getExpectedIndentFromTokens(tokens) {
    for (const token of tokens) {
      const index = token.range[0];
      if (this.ignoreRanges.some(([from, to]) => from <= index && index < to)) {
        return null;
      }

      const expectedIndent = this.getExpectedIndentFromIndex(index);
      if (expectedIndent != null) {
        return expectedIndent;
      }
    }
    return null;
  }
  /** Save expected indent to give tokens */
  saveExpectedIndent({ tokens, expectedIndent }) {
    for (const token of tokens) {
      const offsetInfo = this.offsets.get(token.range[0]);
      if (offsetInfo == null) {
        continue;
      }

      offsetInfo.expectedIndent = offsetInfo.expectedIndent ?? expectedIndent;
    }
  }
}
