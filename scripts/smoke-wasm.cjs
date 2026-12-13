// Smoke test for the wasm-bindgen (nodejs target) build.
// Usage: node scripts/smoke-wasm.cjs <pkg-dir>
const path = require("path");
const assert = require("assert");
const w = require(path.resolve(process.argv[2], "drawnw_wasm.js"));

const ok = w.check('drawnw: "0.1"\nnetwork: { name: t }\n', "en");
assert.deepStrictEqual(ok, { ok: true, errorCount: 0, warningCount: 0, diagnostics: [] });

const bad = w.check('drawnw: "0.1"\nnetwork: { name: t }\ndevices:\n  - { id: d, site: x }\n', "ja");
assert.strictEqual(bad.ok, false);
assert.strictEqual(bad.diagnostics[0].rule, "R-1");
assert.strictEqual(bad.diagnostics[0].span.start.line, 4);
assert.match(bad.diagnostics[0].message, /sites\[\]\.id に存在しません/);

assert.match(w.checkText("drawnw: 0.1\nnetwork: { name: t }\n", "f.yaml", "en"), /without quotes/);
assert.ok(w.schema().$defs.Link);
console.log("wasm smoke test passed");
