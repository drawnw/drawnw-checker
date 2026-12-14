// Builds the npm package: drawnw-wasm (wasm32) → wasm-bindgen for Node.js and for the web → dist/.
//
//   dist/node/  wasm-bindgen --target nodejs (CommonJS, loads the .wasm synchronously)
//   dist/web/   wasm-bindgen --target web    (ES module, call `await init()` first)
//
// Needs the wasm32-unknown-unknown target and wasm-bindgen-cli of the same version as the
// wasm-bindgen crate in Cargo.lock.
//
// Usage: node scripts/build.mjs
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { brotliCompressSync, constants, gzipSync } from "node:zlib";

const root = fileURLToPath(new URL("../../../", import.meta.url));
const dist = fileURLToPath(new URL("../dist/", import.meta.url));
const run = (cmd, args) => execFileSync(cmd, args, { cwd: root, stdio: "inherit" });

const lock = readFileSync(`${root}Cargo.lock`, "utf8");
const want = lock.match(/name = "wasm-bindgen"\nversion = "([^"]+)"/)[1];
let have;
try {
  have = execFileSync("wasm-bindgen", ["--version"], { encoding: "utf8" }).trim().split(" ")[1];
} catch {
  have = "(not installed)";
}
if (have !== want) {
  console.error(`wasm-bindgen-cli ${want} is required (found ${have}).`);
  console.error(`Install it with: cargo install wasm-bindgen-cli --version ${want} --locked`);
  process.exit(1);
}

run("cargo", [
  "build",
  "-p",
  "drawnw-wasm",
  "--target",
  "wasm32-unknown-unknown",
  "--profile",
  "wasm-release",
]);
const wasm = `${root}target/wasm32-unknown-unknown/wasm-release/drawnw_wasm.wasm`;

rmSync(dist, { recursive: true, force: true });
for (const target of ["nodejs", "web"]) {
  const out = `${dist}${target === "nodejs" ? "node" : "web"}`;
  mkdirSync(out, { recursive: true });
  run("wasm-bindgen", ["--target", target, "--out-dir", out, wasm]);
}
// The package is "type": "module"; the nodejs target is CommonJS.
writeFileSync(`${dist}node/package.json`, '{ "type": "commonjs" }\n');

const bytes = readFileSync(`${dist}web/drawnw_wasm_bg.wasm`);
const kib = (n) => `${(n / 1024).toFixed(0)} KiB`;
const gzip = gzipSync(bytes, { level: 9 }).length;
const br = brotliCompressSync(bytes, {
  params: { [constants.BROTLI_PARAM_QUALITY]: 11 },
}).length;
console.log(
  `drawnw_wasm_bg.wasm: ${kib(bytes.length)} (gzip ${kib(gzip)}, brotli ${kib(br)})`,
);
