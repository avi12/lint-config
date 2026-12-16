const NORMAL = "normal";
const BREAK = "break:";
const CONTINUE = "continue:";
const UNLABELED = "";
const NONE = new Set();

function only(kind) {
  return new Set([kind]);
}

function union(...sets) {
  const result = new Set();
  for (const set of sets) {
    for (const kind of set) {
      result.add(kind);
    }
  }

  return result;
}

function isConstantTruthy(test) {
  return !test || (test.type === "Literal" && Boolean(test.value));
}

function completionOfList(statements) {
  const exits = new Set();
  for (const statement of statements) {
    const completion = completionOf(statement);
    for (const kind of completion) {
      if (kind !== NORMAL) {
        exits.add(kind);
      }
    }

    if (!completion.has(NORMAL)) {
      return exits;
    }
  }

  exits.add(NORMAL);
  return exits;
}

function withoutLoopJumps({ completion, label }) {
  const result = new Set();
  let isBroken = false;
  for (const kind of completion) {
    const isOwnBreak = kind === `${BREAK}${UNLABELED}` || (label && kind === `${BREAK}${label}`);
    const isOwnContinue = kind === `${CONTINUE}${UNLABELED}` || (label && kind === `${CONTINUE}${label}`);
    if (isOwnBreak) {
      isBroken = true;
    } else if (!isOwnContinue && kind !== NORMAL) {
      result.add(kind);
    }
  }

  return {
    result,
    isBroken
  };
}

function completionOfLoop({ node, label }) {
  const body = completionOf(node.body);
  const { result, isBroken } = withoutLoopJumps({
    completion: body,
    label
  });
  const isInfinite = (node.type === "WhileStatement" || node.type === "ForStatement") && isConstantTruthy(node.test);
  const isDoInfinite = node.type === "DoWhileStatement" && isConstantTruthy(node.test);
  const isBodyEntered = node.type === "DoWhileStatement";
  const canReachTest =
    !isBodyEntered ||
    body.has(NORMAL) ||
    body.has(`${CONTINUE}${UNLABELED}`) ||
    (label && body.has(`${CONTINUE}${label}`));
  const isLeftByTest = !isInfinite && !isDoInfinite && canReachTest;
  if (isBroken || isLeftByTest) {
    result.add(NORMAL);
  }

  return result;
}

function completionOfSwitch(node) {
  const exits = new Set();
  let isFallingThrough = false;
  for (const switchCase of node.cases) {
    const completion = completionOfList(switchCase.consequent);
    isFallingThrough = completion.has(NORMAL);
    for (const kind of completion) {
      if (kind === `${BREAK}${UNLABELED}`) {
        exits.add(NORMAL);
      } else if (kind !== NORMAL) {
        exits.add(kind);
      }
    }
  }

  const hasDefault = node.cases.some(switchCase => switchCase.test === null);
  if (!hasDefault || isFallingThrough || node.cases.length === 0) {
    exits.add(NORMAL);
  }

  return exits;
}

function completionOfTry(node) {
  const block = completionOf(node.block);
  const handler = node.handler ? completionOf(node.handler.body) : NONE;
  const finalizer = node.finalizer ? completionOf(node.finalizer) : only(NORMAL);
  if (!finalizer.has(NORMAL)) {
    return finalizer;
  }

  return union(block, handler, new Set([...finalizer].filter(kind => kind !== NORMAL)));
}

function completionOfLabeled(node) {
  const { name } = node.label;
  const isLoop = /^(?:While|DoWhile|For|ForIn|ForOf)Statement$/u.test(node.body.type);
  const completion = isLoop
    ? completionOfLoop({
        node: node.body,
        label: name
      })
    : completionOf(node.body);
  const result = new Set();
  for (const kind of completion) {
    result.add(kind === `${BREAK}${name}` ? NORMAL : kind);
  }

  return result;
}

/** How a statement can end: normally, or by an unlabeled or labeled break or continue; return and throw are absent */
function completionOf(node) {
  switch (node.type) {
    case "ReturnStatement":
    case "ThrowStatement":
      return NONE;
    case "BreakStatement":
      return only(`${BREAK}${node.label ? node.label.name : UNLABELED}`);
    case "ContinueStatement":
      return only(`${CONTINUE}${node.label ? node.label.name : UNLABELED}`);
    case "BlockStatement":
    case "StaticBlock":
      return completionOfList(node.body);
    case "IfStatement":
      return union(completionOf(node.consequent), node.alternate ? completionOf(node.alternate) : only(NORMAL));
    case "WhileStatement":
    case "DoWhileStatement":
    case "ForStatement":
    case "ForInStatement":
    case "ForOfStatement":
      return completionOfLoop({
        node,
        label: null
      });
    case "SwitchStatement":
      return completionOfSwitch(node);
    case "TryStatement":
      return completionOfTry(node);
    case "LabeledStatement":
      return completionOfLabeled(node);
    default:
      return only(NORMAL);
  }
}

/** Whether running off the end of a function body is reachable */
function canReachEnd(functionNode) {
  return functionNode.body.type !== "BlockStatement" || completionOf(functionNode.body).has(NORMAL);
}

/**
 * Calls back with every function expression whose end is reachable without a return, or (with
 * `treatUndefinedAsUnspecified`) whose last return has no value
 */
export function executeOnFunctionsWithoutReturn({ treatUndefinedAsUnspecified, callback }) {
  let functionInfo = null;
  function isValidReturn() {
    return !canReachEnd(functionInfo.node) && (!treatUndefinedAsUnspecified || functionInfo.hasReturnValue);
  }

  return {
    ":function"(node) {
      functionInfo = {
        upper: functionInfo,
        node,
        hasReturnValue: false
      };
    },
    ReturnStatement(node) {
      if (functionInfo) {
        functionInfo.hasReturnValue = Boolean(node.argument);
      }
    },
    ":function:exit"(node) {
      const isChecked =
        node.type === "FunctionExpression" || (node.type === "ArrowFunctionExpression" && !node.expression);
      const isMissingReturn = isChecked && !isValidReturn();
      if (isMissingReturn) {
        callback(node);
      }

      functionInfo = functionInfo.upper;
    }
  };
}
