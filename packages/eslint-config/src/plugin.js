import expandSvelteBlock from "./local-rules/expand-svelte-block.js";
import noPaddedTag from "./local-rules/no-padded-tag.js";

/** The `local/*` rules. */
export const localPlugin = {
  rules: {
    "expand-svelte-block": expandSvelteBlock,
    "no-padded-tag": noPaddedTag
  }
};
