// Runs the WASI build of drawnw-check under Node. The current directory is mounted at /w.
// Usage: node --no-warnings scripts/run-wasi.mjs <drawnw-check.wasm> [args...]
import { WASI } from "node:wasi";
import { readFile } from "node:fs/promises";
const [wasmPath, ...args] = process.argv.slice(2);
const wasi = new WASI({ version: "preview1", args: ["drawnw-check", ...args], env: {}, preopens: { "/w": process.cwd() }, returnOnExit: true });
const mod = await WebAssembly.compile(await readFile(wasmPath));
const inst = await WebAssembly.instantiate(mod, wasi.getImportObject());
process.exitCode = wasi.start(inst);
