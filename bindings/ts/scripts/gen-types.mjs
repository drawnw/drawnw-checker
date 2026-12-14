// Generates types/drawnw.d.ts from the drawnw JSON Schema.
//
// The schema is taken from `drawnw-check --print-schema`, i.e. the schema embedded in the
// checker and read by drawnw-syntax, so the types always match what the checker validates.
//
// Usage: node scripts/gen-types.mjs [--check]
//   --check  fail if types/drawnw.d.ts is not up to date (for CI)
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { compile } from "json-schema-to-typescript";

const out = fileURLToPath(new URL("../types/drawnw.d.ts", import.meta.url));
const check = process.argv.includes("--check");

const schema = JSON.parse(
  execFileSync("cargo", ["run", "--quiet", "-p", "drawnw-cli", "--", "--print-schema"], {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "inherit"],
  }),
);
// The schema's title ("drawnw") names the file format; the root type is the whole document.
schema.title = "DrawnwDocument";

const ts = await compile(schema, "DrawnwDocument", {
  bannerComment: [
    "/**",
    " * Types of a drawnw document, generated from the drawnw JSON Schema (drawnw/spec).",
    " * Do not edit: run `npm run gen:types` in bindings/ts.",
    " *",
    " * The schema cannot express every rule (see docs/spec.md of drawnw/spec); use `check` for those.",
    " */",
  ].join("\n"),
  additionalProperties: false,
  unreachableDefinitions: true,
  style: { singleQuote: false, semi: true, printWidth: 100 },
});

if (check) {
  let current = "";
  try {
    current = readFileSync(out, "utf8");
  } catch {}
  if (current !== ts) {
    console.error("types/drawnw.d.ts is out of date. Run `npm run gen:types` in bindings/ts.");
    process.exit(1);
  }
  console.log("types/drawnw.d.ts is up to date");
} else {
  writeFileSync(out, ts);
  console.log(`wrote ${out}`);
}
