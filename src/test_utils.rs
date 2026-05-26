//! Shared test utilities for unit tests across disciplines.

use std::path::PathBuf;

use crate::{LineMap, ParsedFile};

/// Parse a Rust source string into a `ParsedFile` for testing.
pub fn parse_source(source: &str) -> ParsedFile {
    ParsedFile {
        path: PathBuf::from("test.rs"),
        content: source.to_string(),
        syntax: syn::parse_file(source).unwrap(),
        line_map: LineMap::new(source),
    }
}
