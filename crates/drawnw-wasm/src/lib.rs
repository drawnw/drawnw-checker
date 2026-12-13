//! Browser / Node.js bindings for drawnw-core.
//!
//! ```js
//! import init, { check, checkText } from "./pkg/drawnw_wasm.js";
//! await init();
//! const result = check(yamlText, "ja");   // { ok, errorCount, warningCount, diagnostics: [...] }
//! console.log(checkText(yamlText, "net.yaml", "en"));
//! ```

use drawnw::check::{render, Lang, RenderedDiagnostic};
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const TS_TYPES: &str = r#"
export interface Pos { line: number; column: number }
export interface Span { start: Pos; end: Pos }
export interface Diagnostic {
  /** "YAML" | "SCHEMA" | spec.md rule ID such as "R-1" | checker warning such as "W-1" */
  rule: string;
  severity: "error" | "warning";
  /** JSON Pointer to the offending value */
  pointer: string;
  span: Span | null;
  message: string;
}
export interface CheckResult { ok: boolean; errorCount: number; warningCount: number; diagnostics: Diagnostic[] }
"#;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CheckResult {
    ok: bool,
    error_count: usize,
    warning_count: usize,
    diagnostics: Vec<RenderedDiagnostic>,
}

fn lang_of(lang: Option<String>) -> Lang {
    lang.as_deref().map_or(Lang::En, Lang::from_tag)
}

fn to_js<T: Serialize>(value: &T) -> Result<JsValue, JsError> {
    value
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .map_err(|e| JsError::new(&e.to_string()))
}

/// Checks a drawnw document. `lang` is a language tag ("ja", "en", "ja-JP", …; default "en").
#[wasm_bindgen(unchecked_return_type = "CheckResult")]
pub fn check(src: &str, lang: Option<String>) -> Result<JsValue, JsError> {
    let report = drawnw::check::check(src);
    to_js(&CheckResult {
        ok: report.is_ok(),
        error_count: report.error_count(),
        warning_count: report.warning_count(),
        diagnostics: report.to_rendered(lang_of(lang)),
    })
}

/// Same as `check`, but returns the human-readable text produced by the CLI (no colors).
#[wasm_bindgen(js_name = checkText)]
pub fn check_text(src: &str, file_name: Option<String>, lang: Option<String>) -> String {
    let report = drawnw::check::check(src);
    render::report(
        &report,
        src,
        file_name.as_deref().unwrap_or("<input>"),
        lang_of(lang),
        render::Style::default(),
    )
}

/// The embedded drawnw JSON Schema as a plain object.
#[wasm_bindgen]
pub fn schema() -> Result<JsValue, JsError> {
    to_js(drawnw::check::schema_json())
}

/// Version of this checker.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
