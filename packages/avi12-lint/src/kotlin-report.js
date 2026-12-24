const KTLINT_LINE = /^(.+?):(\d+):(\d+): (.*) \((?:[\w-]+):([\w-]+)\)$/;
const DETEKT_LINE = /^(.+?):(\d+):(\d+): (.*) \[(\w+)\]$/;
const NOISE_LINES = [
  /^WARNING: /,
  /^\d\d:\d\d:\d\d\.\d+ \[main\] WARN /,
  /^Analysis failed with /,
  /^Summary error count/,
  /^ {2}[\w-]+:[\w-]+: \d+$/,
  /^\s*$/
];

/**
 * One consistent report for ktlint, detekt and the native `kotlin-lint` (tool `native`, which prints either format): each finding as `file:line:column  tool/rule  message`, then a count.
 * `rules` (`{ mode: "only" | "except", names }`) keeps only, or drops, the findings of those rules, so one detekt run can answer for a part of the rules.
 * `tool` names which parser reads a line, and a path under `cwd` is written relative to it; JVM warnings, detekt's own verdict and ktlint's summary table are dropped,
 * and anything else (a crash, an invalid config) is kept as it came so a failure is never hidden. Pure.
 */
export function formatReport({ tool, text, cwd = "", rules }) {
  const prefix = cwd === "" ? undefined : `${cwd.replaceAll("\\", "/").replace(/\/+$/, "")}/`;
  function relative(file) {
    const unified = file.replaceAll("\\", "/");
    return prefix && unified.startsWith(prefix) ? unified.slice(prefix.length) : file;
  }

  const isNative = tool === "native";
  const findings = [];
  const others = [];
  for (const line of text.split(/\r?\n/)) {
    const ktlint = tool === "detekt" ? undefined : KTLINT_LINE.exec(line);
    const detekt = tool === "ktlint" ? undefined : DETEKT_LINE.exec(line);
    const match = ktlint ?? detekt;
    if (match) {
      const [, file, row, column, message, rule] = match;
      const nativeLabel = ktlint ? "ktlint" : "detekt";
      const label = isNative ? nativeLabel : tool;
      const isListed = rules?.names.includes(rule) ?? false;
      const isKept = !rules || isListed === (rules.mode === "only");
      if (!isKept) {
        continue;
      }

      findings.push(`${relative(file)}:${row}:${column}  ${label}/${rule}  ${message}`);
      continue;
    }

    const isNoise = NOISE_LINES.some(noise => noise.test(line));
    if (!isNoise) {
      others.push(line);
    }
  }

  const noun = findings.length === 1 ? "finding" : "findings";
  const summaryTool = isNative ? "kotlin-lint" : tool;
  const summary = findings.length > 0 ? [`avi12-lint: ${summaryTool}: ${findings.length} ${noun}`] : [];
  const lines = [...findings, ...others, ...summary];
  return lines.length > 0 ? `${lines.join("\n")}\n` : "";
}
