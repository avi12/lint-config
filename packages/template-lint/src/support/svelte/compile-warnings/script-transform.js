import typescript from "typescript";

/** The `<script>` body transpiled to JavaScript with its source map, as eslint-plugin-svelte feeds the compiler */
export function transformScript({ node, text }) {
  const inputRange = [node.startTag.range[1], node.endTag ? node.endTag.range[0] : node.range[1]];
  const code = text.slice(...inputRange);
  try {
    const output = typescript.transpileModule(code, {
      reportDiagnostics: false,
      compilerOptions: {
        target: typescript.ScriptTarget.ESNext,
        module: typescript.ModuleKind.ESNext,
        importsNotUsedAsValues: typescript.ImportsNotUsedAsValues.Preserve,
        preserveValueImports: true,
        verbatimModuleSyntax: true,
        sourceMap: true
      }
    });
    return {
      inputRange,
      output: output.outputText,
      mappings: JSON.parse(output.sourceMapText).mappings
    };
  } catch {
    return null;
  }
}
