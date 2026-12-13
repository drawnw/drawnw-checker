//! YAML loading for [drawnw](https://github.com/drawnw/spec) files.
//!
//! Reads a YAML document into a `serde_json::Value` using the YAML 1.2 core schema and
//! records where each value came from (JSON Pointer → source span).
//! This is the single YAML reader shared by checking and, later, editing, so every
//! drawnw tool interprets a file the same way. The crate performs no I/O.

mod error;
mod load;
mod span;

pub use error::{SyntaxError, SyntaxErrorKind};
pub use load::{escape, load, Loaded, SpanMap, MAX_ALIAS_NODES};
pub use span::{Pos, Span};

/// Strips a UTF-8 byte order mark. All positions refer to the text after stripping.
pub fn strip_bom(src: &str) -> &str {
    src.strip_prefix('\u{feff}').unwrap_or(src)
}
