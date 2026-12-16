function sortedLastIndex({ array, value }) {
  let lower = 0;
  let upper = array.length;
  while (lower < upper) {
    const middle = Math.floor(lower + (upper - lower) / 2);
    const target = array[middle];
    if (target < value) {
      lower = middle + 1;
    } else if (target > value) {
      upper = middle;
    } else {
      return middle + 1;
    }
  }

  return upper;
}

/** Index and line/column conversion for a text that is not the linted file */
export class LinesAndColumns {
  constructor(code) {
    const lineStartIndices = [0];
    for (let index = 0; index < code.length; index++) {
      const character = code[index];
      if (character === "\r") {
        if (code[index + 1] === "\n") {
          index++;
        }

        lineStartIndices.push(index + 1);
      } else if (character === "\n") {
        lineStartIndices.push(index + 1);
      }
    }

    this.lineStartIndices = lineStartIndices;
  }

  getLocFromIndex(index) {
    const lineNumber = sortedLastIndex({
      array: this.lineStartIndices,
      value: index
    });
    return {
      line: lineNumber,
      column: index - this.lineStartIndices[lineNumber - 1]
    };
  }

  getIndexFromLoc(loc) {
    return this.lineStartIndices[loc.line - 1] + loc.column;
  }
}
