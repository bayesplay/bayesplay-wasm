#!/usr/bin/env node
import { parseArgs } from "node:util";
import { inlineWasm } from "../src/index.js";

const usage = `Usage: wasm-inline [--pkg <dir>] [--out <dir>]

Inline wasm-pack --target web output into a self-contained ES module.

  --pkg <dir>   wasm-pack output directory (default: pkg)
  --out <dir>   where to write the module   (default: dist)
  -h, --help    show this help`;

let values;
try {
  ({ values } = parseArgs({
    options: {
      pkg: { type: "string", default: "pkg" },
      out: { type: "string", default: "dist" },
      help: { type: "boolean", short: "h" },
    },
  }));
} catch (err) {
  console.error(`wasm-inline: ${err.message}\n\n${usage}`);
  process.exit(2);
}

if (values.help) {
  console.log(usage);
} else {
  try {
    inlineWasm({ pkgDir: values.pkg, outDir: values.out, log: console.log });
  } catch (err) {
    console.error(`wasm-inline: ${err.message}`);
    process.exit(1);
  }
}
