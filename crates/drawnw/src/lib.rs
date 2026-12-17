//! Entry point for working with [drawnw](https://github.com/drawnw/spec) files.
//!
//! - [`syntax`]: reading YAML into values with source positions
//! - [`check`]: checking a file against the schema and the semantic constraints of `docs/spec.md`
//!
//! Bindings (CLI, WebAssembly) depend on this crate rather than on the individual crates.

pub use drawnw_check as check;
pub use drawnw_syntax as syntax;
