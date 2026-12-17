// The web build, which browsers and bundlers get. In a browser `init()` fetches the .wasm next to
// the module; here the bytes are passed in.
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import init, * as w from "../dist/web/drawnw_wasm.js";
import { run } from "./cases.mjs";

test("web build", async () => {
  await init({ module_or_path: await readFile(new URL("../dist/web/drawnw_wasm_bg.wasm", import.meta.url)) });
  run(w);
});
