function childPatternsOf(pattern) {
  switch (pattern.type) {
    case "ArrayPattern": {
      return pattern.elements.filter(Boolean);
    }
    case "ObjectPattern": {
      return pattern.properties
        .filter(property => property.type === "Property" || property.type === "RestElement")
        .map(property => (property.type === "Property" ? property.value : property));
    }
    case "AssignmentPattern": {
      return [pattern.left];
    }
    case "RestElement": {
      return [pattern.argument];
    }
    default: {
      return [];
    }
  }
}

/**
 * Every identifier a destructuring pattern binds, breadth first
 * @yields {object} each bound identifier
 */
export function* iterateIdentifiers(node) {
  const buffer = [node];
  for (let pattern = buffer.shift(); pattern; pattern = buffer.shift()) {
    if (pattern.type === "Identifier") {
      yield pattern;
    } else {
      buffer.push(...childPatternsOf(pattern));
    }
  }
}
