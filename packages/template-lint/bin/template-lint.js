#!/usr/bin/env node
import { run } from "#template-lint/src/cli.js";

process.exitCode = await run({ argv: process.argv.slice(2) });
