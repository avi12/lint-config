const KTLINT_LINE = /^(.+?):(\d+):(\d+): (.*) \((?:[\w-]+):([\w-]+)\)$/;
const DETEKT_LINE = /^(.+?):(\d+):(\d+): (.*) \[(\w+)\]$/;

/**
 * The report of the native `kotlin-lint`, which prints each finding in ktlint's or detekt's format: each one as
 * `file:line:column  tool/rule  message`, then a count. A path under `cwd` is written relative to it, blank lines are
 * dropped and anything else (a crash, an invalid config) is kept as it came so a failure is never hidden. Pure.
 */
export function formatReport({ text, cwd = "" }) {
  const prefix = cwd === "" ? undefined : `${cwd.replaceAll("\\", "/").replace(/\/+$/, "")}/`;
  function relative(file) {
    const unified = file.replaceAll("\\", "/");
    return prefix && unified.startsWith(prefix) ? unified.slice(prefix.length) : file;
  }

  const findings = [];
  const others = [];
  for (const line of text.split(/\r?\n/)) {
    const ktlint = KTLINT_LINE.exec(line);
    const match = ktlint ?? DETEKT_LINE.exec(line);
    if (match) {
      const [, file, row, column, message, rule] = match;
      findings.push(`${relative(file)}:${row}:${column}  ${ktlint ? "ktlint" : "detekt"}/${rule}  ${message}`);
    } else if (line.trim() !== "") {
      others.push(line);
    }
  }

  const noun = findings.length === 1 ? "finding" : "findings";
  const summary = findings.length > 0 ? [`avi12-lint: kotlin-lint: ${findings.length} ${noun}`] : [];
  const lines = [...findings, ...others, ...summary];
  return lines.length > 0 ? `${lines.join("\n")}\n` : "";
}
