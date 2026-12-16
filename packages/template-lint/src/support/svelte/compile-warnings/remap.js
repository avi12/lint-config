import { decode } from "@jridgewell/sourcemap-codec";

import { LinesAndColumns } from "./lines-and-columns.js";

function remapPosition({ decoded, position }) {
  const lineMaps = decoded[position.line - 1];
  if (!lineMaps?.length) {
    for (let line = position.line - 1; line >= 0; line--) {
      const previousLineMaps = decoded[line];
      if (previousLineMaps?.length) {
        const [, , sourceLine, sourceColumn] = previousLineMaps.at(-1);
        return {
          line: sourceLine + 1,
          column: sourceColumn
        };
      }
    }

    return {
      line: -1,
      column: -1
    };
  }

  for (let index = 0; index < lineMaps.length - 1; index++) {
    const [generatedColumn, , sourceLine, sourceColumn] = lineMaps[index];
    const isInSegment = generatedColumn <= position.column && position.column < lineMaps[index + 1][0];
    if (isInSegment) {
      return {
        line: sourceLine + 1,
        column: sourceColumn + (position.column - generatedColumn)
      };
    }
  }

  const [generatedColumn, , sourceLine, sourceColumn] = lineMaps.at(-1);
  return {
    line: sourceLine + 1,
    column: sourceColumn + (position.column - generatedColumn)
  };
}

/** Splices transpiled script output into the component text and maps compiler positions back to the original */
export class RemapContext {
  constructor({ text, sourceCode }) {
    this.text = text;
    this.sourceCode = sourceCode;
    this.originalStart = 0;
    this.code = "";
    this.locs = null;
    this.mapIndexes = [];
  }

  appendOriginal(endIndex) {
    const codeStart = this.code.length;
    const start = this.originalStart;
    this.code += this.text.slice(start, endIndex);
    this.originalStart = endIndex;
    const offset = start - codeStart;
    this.mapIndexes.push({
      range: [codeStart, this.code.length],
      remap: index => index + offset
    });
  }

  postprocess() {
    this.appendOriginal(this.text.length);
    return this.code;
  }

  appendTranspile(output) {
    const endIndex = output.inputRange[1];
    const codeStart = this.code.length;
    const start = this.originalStart;
    const inputText = this.text.slice(start, endIndex);
    const outputText = `${output.output}\n`;
    this.code += outputText;
    this.originalStart = endIndex;
    let outputLocs = null;
    let inputLocs = null;
    let decoded = null;
    this.mapIndexes.push({
      range: [codeStart, this.code.length],
      remap(index) {
        outputLocs ??= new LinesAndColumns(outputText);
        inputLocs ??= new LinesAndColumns(inputText);
        decoded ??= decode(output.mappings);
        const position = outputLocs.getLocFromIndex(index - codeStart);
        const inputPosition = remapPosition({
          decoded,
          position
        });
        return inputLocs.getIndexFromLoc(inputPosition) + start;
      }
    });
  }

  remapIndex(index) {
    for (const mapIndex of this.mapIndexes) {
      const isInRange = mapIndex.range[0] <= index && index < mapIndex.range[1];
      if (isInRange) {
        return mapIndex.remap(index);
      }
    }

    return null;
  }

  remapLocs(points) {
    this.locs ??= new LinesAndColumns(this.code);
    let start;
    let end;
    if (points.start) {
      const remapped = this.remapIndex(this.locs.getIndexFromLoc(points.start));
      if (remapped) {
        start = {
          ...this.sourceCode.getLocFromIndex(remapped),
          character: remapped
        };
      }
    }

    if (points.end) {
      const remapped = this.remapIndex(this.locs.getIndexFromLoc(points.end) - 1);
      if (remapped) {
        const character = remapped + 1;
        end = {
          ...this.sourceCode.getLocFromIndex(character),
          character
        };
      }
    }

    return {
      start,
      end
    };
  }
}
