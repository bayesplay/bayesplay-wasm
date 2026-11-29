export interface InlineWasmOptions {
  /** wasm-pack output directory (default: "pkg"). */
  pkgDir?: string;
  /** Directory to write the inlined module into (default: "dist"). */
  outDir?: string;
  /** Receives one line per progress message (default: silent). */
  log?: (message: string) => void;
}

export interface InlineWasmResult {
  /** File name of the copied wasm-bindgen glue inside outDir. */
  glue: string;
  /** Size of the inlined .wasm binary in bytes. */
  wasmBytes: number;
  /** Files written to outDir, relative to it. */
  files: string[];
}

/**
 * Turn `wasm-pack build --target web` output into a self-contained ES
 * module (`<outDir>/index.js` + `index.d.ts`) with the binary inlined.
 */
export function inlineWasm(options?: InlineWasmOptions): InlineWasmResult;
