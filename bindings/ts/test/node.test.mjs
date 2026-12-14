// The Node.js build, loaded through the package's own "exports" (the "node" condition).
import { createRequire } from "node:module";
import { test } from "node:test";
import * as w from "@drawnw/core";
import { run } from "./cases.mjs";

test("import (node condition)", () => run(w));

test("require (node condition)", () => {
  run(createRequire(import.meta.url)("@drawnw/core"));
});
