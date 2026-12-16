/**
 * The token half of ESLint's `SourceCode`: tokens and comments of a parsed file, found by binary search on their
 * ranges. Every method takes ESLint's options shape (`number` = skip, or `{ skip, count, filter, includeComments }`).
 */

function rangeOf(nodeOrToken) {
  return nodeOrToken.range;
}

/** First index whose start is at or after `offset` */
function firstIndexFrom({ items, offset }) {
  let low = 0;
  let high = items.length;
  while (low < high) {
    const middle = (low + high) >>> 1;
    if (items[middle].range[0] < offset) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }

  return low;
}

/** First index whose end is after `offset` */
function firstIndexEndingAfter({ items, offset }) {
  let low = 0;
  let high = items.length;
  while (low < high) {
    const middle = (low + high) >>> 1;
    if (items[middle].range[1] <= offset) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }

  return low;
}

function normalize(options) {
  if (typeof options === "number") {
    return {
      skip: options,
      count: undefined,
      filter: undefined,
      includeComments: false
    };
  }

  if (typeof options === "function") {
    return {
      skip: 0,
      count: undefined,
      filter: options,
      includeComments: false
    };
  }

  return {
    skip: options?.skip ?? 0,
    count: options?.count,
    filter: options?.filter,
    includeComments: options?.includeComments ?? false
  };
}

function pick({ items, indexes, options }) {
  const { skip, filter } = normalize(options);
  let skipped = 0;
  for (const i of indexes) {
    const item = items[i];
    if (filter && !filter(item)) {
      continue;
    }

    if (skipped < skip) {
      skipped++;
      continue;
    }

    return item;
  }

  return null;
}

function collect({ items, indexes, options, fallbackCount }) {
  const { count = fallbackCount, filter } = normalize(options);
  const result = [];
  for (const i of indexes) {
    const item = items[i];
    if (filter && !filter(item)) {
      continue;
    }

    result.push(item);

    if (count !== undefined && result.length >= count) {
      break;
    }
  }

  return result;
}

function* ascending({ from, to }) {
  for (let i = from; i < to; i++) {
    yield i;
  }
}

function* descending({ from, to }) {
  for (let i = from; i >= to; i--) {
    yield i;
  }
}

export function createTokenStore({ tokens, comments }) {
  const all = [...tokens, ...comments].sort((left, right) => left.range[0] - right.range[0]);

  function itemsFor(options) {
    return normalize(options).includeComments ? all : tokens;
  }

  function between({ items, start, end }) {
    return {
      from: firstIndexFrom({
        items,
        offset: start
      }),
      to: firstIndexEndingAfter({
        items,
        offset: end
      })
    };
  }

  function tokensWithin({ items, node }) {
    const [start, end] = rangeOf(node);
    const from = firstIndexFrom({
      items,
      offset: start
    });
    let to = from;
    while (to < items.length && items[to].range[1] <= end) {
      to++;
    }

    return {
      from,
      to
    };
  }

  return {
    tokensAndComments: all,
    getFirstToken(node, options) {
      const items = itemsFor(options);
      const { from, to } = tokensWithin({
        items,
        node
      });
      return pick({
        items,
        indexes: ascending({
          from,
          to
        }),
        options
      });
    },
    getFirstTokens(node, options) {
      const items = itemsFor(options);
      const { from, to } = tokensWithin({
        items,
        node
      });
      return collect({
        items,
        indexes: ascending({
          from,
          to
        }),
        options
      });
    },
    getLastToken(node, options) {
      const items = itemsFor(options);
      const { from, to } = tokensWithin({
        items,
        node
      });
      return pick({
        items,
        indexes: descending({
          from: to - 1,
          to: from
        }),
        options
      });
    },
    getLastTokens(node, options) {
      const items = itemsFor(options);
      const { from, to } = tokensWithin({
        items,
        node
      });
      return collect({
        items,
        indexes: descending({
          from: to - 1,
          to: from
        }),
        options
      }).reverse();
    },
    getTokenBefore(node, options) {
      const items = itemsFor(options);
      const before =
        firstIndexEndingAfter({
          items,
          offset: rangeOf(node)[0]
        }) - 1;
      return pick({
        items,
        indexes: descending({
          from: before,
          to: 0
        }),
        options
      });
    },
    getTokensBefore(node, options) {
      const items = itemsFor(options);
      const before =
        firstIndexEndingAfter({
          items,
          offset: rangeOf(node)[0]
        }) - 1;
      return collect({
        items,
        indexes: descending({
          from: before,
          to: 0
        }),
        options
      }).reverse();
    },
    getTokenAfter(node, options) {
      const items = itemsFor(options);
      const after = firstIndexFrom({
        items,
        offset: rangeOf(node)[1]
      });
      return pick({
        items,
        indexes: ascending({
          from: after,
          to: items.length
        }),
        options
      });
    },
    getTokensAfter(node, options) {
      const items = itemsFor(options);
      const after = firstIndexFrom({
        items,
        offset: rangeOf(node)[1]
      });
      return collect({
        items,
        indexes: ascending({
          from: after,
          to: items.length
        }),
        options
      });
    },
    getTokens(node, beforeOrOptions, afterCount) {
      const isPadded = typeof beforeOrOptions === "number" || typeof afterCount === "number";
      const items = isPadded ? tokens : itemsFor(beforeOrOptions);
      const { from, to } = tokensWithin({
        items,
        node
      });
      if (!isPadded) {
        return collect({
          items,
          indexes: ascending({
            from,
            to
          }),
          options: beforeOrOptions
        });
      }

      return items.slice(Math.max(0, from - (beforeOrOptions ?? 0)), to + (afterCount ?? 0));
    },
    getTokensBetween(left, right, paddingOrOptions) {
      const isPadded = typeof paddingOrOptions === "number";
      const items = isPadded ? tokens : itemsFor(paddingOrOptions);
      const { from, to } = between({
        items,
        start: rangeOf(left)[1],
        end: rangeOf(right)[0]
      });
      if (isPadded) {
        return items.slice(Math.max(0, from - paddingOrOptions), to + paddingOrOptions);
      }

      return collect({
        items,
        indexes: ascending({
          from,
          to
        }),
        options: paddingOrOptions
      });
    },
    getFirstTokenBetween(left, right, options) {
      const items = itemsFor(options);
      const { from, to } = between({
        items,
        start: rangeOf(left)[1],
        end: rangeOf(right)[0]
      });
      return pick({
        items,
        indexes: ascending({
          from,
          to
        }),
        options
      });
    },
    getLastTokenBetween(left, right, options) {
      const items = itemsFor(options);
      const { from, to } = between({
        items,
        start: rangeOf(left)[1],
        end: rangeOf(right)[0]
      });
      return pick({
        items,
        indexes: descending({
          from: to - 1,
          to: from
        }),
        options
      });
    },
    getTokenByRangeStart(offset, options) {
      const items = itemsFor(options);
      const i = firstIndexFrom({
        items,
        offset
      });
      return items[i]?.range[0] === offset ? items[i] : null;
    },
    getCommentsBefore(nodeOrToken) {
      const result = [];
      let i =
        firstIndexEndingAfter({
          items: all,
          offset: rangeOf(nodeOrToken)[0]
        }) - 1;
      while (i >= 0 && comments.includes(all[i])) {
        result.unshift(all[i]);
        i--;
      }

      return result;
    },
    getCommentsAfter(nodeOrToken) {
      const result = [];
      let i = firstIndexFrom({
        items: all,
        offset: rangeOf(nodeOrToken)[1]
      });
      while (i < all.length && comments.includes(all[i])) {
        result.push(all[i]);
        i++;
      }

      return result;
    },
    getCommentsInside(node) {
      const [start, end] = rangeOf(node);
      return comments.filter(comment => comment.range[0] >= start && comment.range[1] <= end);
    },
    commentsExistBetween(left, right) {
      const start = rangeOf(left)[1];
      const end = rangeOf(right)[0];
      return comments.some(comment => comment.range[0] >= start && comment.range[1] <= end);
    }
  };
}
