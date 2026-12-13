//! Validator for [drawnw](https://github.com/drawnw/spec) files.
//!
//! Pipeline: YAML (with positions) → JSON Schema → typed model → semantic rules (`docs/spec.md`).
//! The crate performs no I/O, so the same code runs natively, on WASI and in the browser.

mod cidr;
pub mod diag;
pub mod i18n;
mod model;
pub mod render;
mod rules;
mod schema;
mod yaml;

pub use diag::{rule, Diagnostic, Pos, RenderedDiagnostic, Report, Severity, Span};
pub use i18n::{Lang, Msg};
pub use schema::{schema_json, SCHEMA_YAML};

/// Strips a UTF-8 byte order mark. All positions refer to the text after stripping.
pub fn strip_bom(src: &str) -> &str {
    src.strip_prefix('\u{feff}').unwrap_or(src)
}

/// Checks one drawnw document.
pub fn check(src: &str) -> Report {
    let src = strip_bom(src);
    let loaded = match yaml::load(src) {
        Ok(l) => l,
        Err(diagnostics) => return finish(diagnostics),
    };

    let mut diagnostics = Vec::new();
    schema::validate(&loaded.value, &loaded.spans, &mut diagnostics);
    if !diagnostics.is_empty() {
        // Semantic rules assume a schema-valid document.
        return finish(diagnostics);
    }

    match serde_json::from_value::<model::Doc>(loaded.value) {
        Ok(doc) => finish(rules::check(&doc, &loaded.spans)),
        Err(e) => finish(vec![Diagnostic::error(
            rule::SCHEMA,
            "",
            Msg::SchemaOther {
                detail: format!(
                    "internal error: schema-valid document did not map to the model: {e}"
                ),
            },
        )]),
    }
}

fn finish(mut diagnostics: Vec<Diagnostic>) -> Report {
    // Stable order: by position, then rule.
    diagnostics.sort_by(|a, b| {
        let pa = a.span.map(|s| s.start);
        let pb = b.span.map(|s| s.start);
        pa.cmp(&pb).then_with(|| a.rule.cmp(b.rule))
    });
    Report { diagnostics }
}
