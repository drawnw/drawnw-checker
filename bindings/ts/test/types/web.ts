// Type-checked with moduleResolution "bundler": the web build (init first).
import init, { check, parse, type Diagnostic } from "@drawnw/core";
import type { DrawnwDocument, Endpoint } from "@drawnw/core/types";

await init();
const d: Diagnostic[] = check("drawnw: '0.1'").diagnostics;
const doc = parse("drawnw: '0.1'").value as DrawnwDocument;
const e: Endpoint = { unknown: true };
console.log(d, doc.links?.[0]?.type, e);
