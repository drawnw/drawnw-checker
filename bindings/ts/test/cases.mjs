// Test cases shared by the Node.js and web builds: both must behave the same.
import assert from "node:assert/strict";

export function run(w) {
  const ok = w.check('drawnw: "0.1"\nnetwork: { name: t }\n', "en");
  assert.deepEqual(ok, { ok: true, errorCount: 0, warningCount: 0, diagnostics: [] });

  const bad = w.check('drawnw: "0.1"\nnetwork: { name: t }\ndevices:\n  - { id: d, site: x }\n', "ja");
  assert.equal(bad.ok, false);
  assert.equal(bad.diagnostics[0].rule, "R-1");
  assert.equal(bad.diagnostics[0].pointer, "/devices/0/site");
  assert.equal(bad.diagnostics[0].span.start.line, 4);
  assert.match(bad.diagnostics[0].message, /sites\[\]\.id に存在しません/);

  assert.match(w.checkText("drawnw: 0.1\nnetwork: { name: t }\n", "f.yaml", "en"), /without quotes/);
  assert.ok(w.schema().$defs.Link);

  const parsed = w.parse('# note\ndrawnw: "0.1"\nnetwork: { name: t }\nextra: [1, 2]\n', "en");
  assert.deepEqual(parsed, {
    ok: true,
    value: { drawnw: "0.1", network: { name: "t" }, extra: [1, 2] },
    hasComments: true,
    diagnostics: [],
  });
  assert.equal(w.parse('a: "x # y"\n').hasComments, false);

  const broken = w.parse("a: 1\na: 2\n", "ja");
  assert.equal(broken.ok, false);
  assert.equal(broken.value, null);
  assert.equal(broken.hasComments, false);
  assert.equal(broken.diagnostics[0].rule, "YAML");
  assert.equal(broken.diagnostics[0].span.start.line, 2);
}
