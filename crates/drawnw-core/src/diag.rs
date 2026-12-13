//! Diagnostics produced by the checker.

use serde::Serialize;

use crate::i18n::{Lang, Msg};

/// A position in the source text. Both fields are 1-based; `column` counts Unicode scalar values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Pos {
    pub line: usize,
    pub column: usize,
}

/// A range in the source text (`end` is exclusive).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Span {
    pub start: Pos,
    pub end: Pos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

/// Rule identifiers. Semantic rules use the IDs from `docs/spec.md`;
/// `YAML` and `SCHEMA` cover the two stages that precede them.
/// `W-*` are warnings defined by this checker, not by the spec.
pub mod rule {
    pub const YAML: &str = "YAML";
    pub const SCHEMA: &str = "SCHEMA";
    pub const U1: &str = "U-1";
    pub const U2: &str = "U-2";
    pub const R1: &str = "R-1";
    pub const R2: &str = "R-2";
    pub const R3: &str = "R-3";
    pub const R4: &str = "R-4";
    pub const R5: &str = "R-5";
    pub const R6: &str = "R-6";
    pub const R7: &str = "R-7";
    pub const L1: &str = "L-1";
    pub const L2: &str = "L-2";
    pub const L3: &str = "L-3";
    pub const L4: &str = "L-4";
    pub const L5: &str = "L-5";
    pub const L6: &str = "L-6";
    pub const F1: &str = "F-1";
    pub const F2: &str = "F-2";
    pub const P1: &str = "P-1";
    pub const P2: &str = "P-2";
    /// Warning: an endpoint names an interface that its device does not declare,
    /// although the device declares some interfaces (likely a typo or a naming mismatch).
    pub const W1: &str = "W-1";
    /// Warning: `ipv4` / `ipv6` of an interface or segment is not a valid CIDR of that family.
    pub const W2: &str = "W-2";
    /// Warning: an interface lists an IPv6 link-local address (reference.md: do not record it).
    pub const W3: &str = "W-3";
    /// Warning: a segment address has host bits set (it should be the network address).
    pub const W4: &str = "W-4";
    /// Warning: an interface address lies outside every addressed segment the interface belongs to.
    pub const W5: &str = "W-5";
    /// Warning: a link references a decommissioned circuit.
    pub const W6: &str = "W-6";
    /// Warning: a cable connects two interfaces of the same device.
    pub const W7: &str = "W-7";
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub rule: &'static str,
    pub severity: Severity,
    /// JSON Pointer (RFC 6901) to the offending value, e.g. `/links/2/endpoints/0`.
    pub pointer: String,
    pub span: Option<Span>,
    pub msg: Msg,
}

impl Diagnostic {
    pub fn error(rule: &'static str, pointer: impl Into<String>, msg: Msg) -> Self {
        Self {
            rule,
            severity: Severity::Error,
            pointer: pointer.into(),
            span: None,
            msg,
        }
    }

    pub fn warning(rule: &'static str, pointer: impl Into<String>, msg: Msg) -> Self {
        Self {
            severity: Severity::Warning,
            ..Self::error(rule, pointer, msg)
        }
    }

    pub fn message(&self, lang: Lang) -> String {
        self.msg.render(lang)
    }
}

/// Result of checking one document.
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub diagnostics: Vec<Diagnostic>,
}

impl Report {
    pub fn is_ok(&self) -> bool {
        !self
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error)
    }

    pub fn error_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count()
    }

    pub fn warning_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .count()
    }

    /// Language-resolved, serializable form (used by `--format json` and the wasm API).
    pub fn to_rendered(&self, lang: Lang) -> Vec<RenderedDiagnostic> {
        self.diagnostics
            .iter()
            .map(|d| RenderedDiagnostic {
                rule: d.rule,
                severity: d.severity,
                pointer: d.pointer.clone(),
                span: d.span,
                message: d.message(lang),
            })
            .collect()
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct RenderedDiagnostic {
    pub rule: &'static str,
    pub severity: Severity,
    pub pointer: String,
    pub span: Option<Span>,
    pub message: String,
}
