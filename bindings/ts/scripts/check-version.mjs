// Checks that the npm version matches the Cargo workspace version (and the release tag, if given).
//
// Usage: node scripts/check-version.mjs [vX.Y.Z]
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

const npm = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8")).version;
const meta = JSON.parse(
  execFileSync("cargo", ["metadata", "--no-deps", "--format-version", "1"], { encoding: "utf8" }),
);
const cargo = meta.packages.find((p) => p.name === "drawnw-wasm").version;
const tag = process.argv[2];

const errors = [];
if (npm !== cargo) errors.push(`package.json ${npm} != Cargo workspace ${cargo}`);
if (tag !== undefined && tag !== `v${npm}`) errors.push(`tag ${tag} != v${npm}`);
if (errors.length) {
  for (const e of errors) console.error(e);
  process.exit(1);
}
console.log(`version ${npm}${tag ? ` (tag ${tag})` : ""}`);
