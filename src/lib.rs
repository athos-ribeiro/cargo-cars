//! CARS - Canonical Rust Best Practices Linter
//!
//! This library provides core functionality for analyzing Rust code
//! against Canonical's Rust best practices guidelines.

pub mod analyzer;
pub mod config;
pub mod disciplines;
pub mod fixer;
pub mod reporter;
pub mod suppression;
pub mod spelling;

#[cfg(test)]
pub mod test_utils;

use std::path::PathBuf;
use thiserror::Error;

/// Main trait for discipline implementations
pub trait Discipline {
    /// Unique identifier for this discipline
    fn id(&self) -> &'static str;
    
    /// Analyze a single file and return violations
    fn check(&self, file: &ParsedFile) -> Vec<Violation>;
}

/// Parsed Rust source file with AST
pub struct ParsedFile {
    pub path: PathBuf,
    pub content: String,
    pub syntax: syn::File,
    pub line_map: LineMap,
}

/// Maps byte offsets to line/column positions
pub struct LineMap {
    line_starts: Vec<usize>,
}

impl LineMap {
    pub fn new(content: &str) -> Self {
        let mut line_starts = vec![0];
        for (idx, ch) in content.char_indices() {
            if ch == '\n' {
                line_starts.push(idx + 1);
            }
        }
        Self { line_starts }
    }

    pub fn offset_to_position(&self, offset: usize) -> (usize, usize) {
        for (line_num, &line_start) in self.line_starts.iter().enumerate() {
            if offset < line_start {
                let prev_line_start = if line_num > 0 {
                    self.line_starts[line_num - 1]
                } else {
                    0
                };
                return (line_num, offset - prev_line_start + 1);
            }
        }
        let last_line = self.line_starts.len();
        let last_start = *self.line_starts.last().unwrap_or(&0);
        (last_line, offset - last_start + 1)
    }
}

/// Represents a violation of best practices
#[derive(Debug, Clone)]
pub struct Violation {
    /// Discipline identifier (e.g., "cosmetic")
    pub discipline: &'static str,
    
    /// Specific rule identifier (e.g., "hex_case")
    pub rule: &'static str,
    
    /// Error message for the user
    pub message: String,
    
    /// Source location
    pub location: Location,
    
    /// Optional suggestion for fixing
    pub suggestion: Option<String>,
    
    /// Optional auto-fix
    pub fix: Option<Fix>,
    
    /// Whether this violation can be auto-fixed
    pub auto_fixable: bool,
}

impl Violation {
    /// Create a new violation with required fields. Optional fields default to `None`/`false`.
    pub fn new(
        discipline: &'static str,
        rule: &'static str,
        message: impl Into<String>,
        location: Location,
    ) -> Self {
        Self {
            discipline,
            rule,
            message: message.into(),
            location,
            suggestion: None,
            fix: None,
            auto_fixable: false,
        }
    }

    /// Set the suggestion text.
    pub fn with_suggestion(mut self, suggestion: impl Into<String>) -> Self {
        self.suggestion = Some(suggestion.into());
        self
    }

    /// Set the auto-fix and mark the violation as auto-fixable.
    pub fn with_fix(mut self, fix: Fix) -> Self {
        self.fix = Some(fix);
        self.auto_fixable = true;
        self
    }
}

#[derive(Debug, Clone)]
pub struct Location {
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
    pub length: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct Fix {
    pub description: String,
    pub edits: Vec<TextEdit>,
}

#[derive(Debug, Clone)]
pub struct TextEdit {
    pub start: usize,  // Byte offset
    pub end: usize,    // Byte offset
    pub replacement: String,
}

#[derive(Error, Debug)]
pub enum CarsError {
    #[error("Failed to parse file: {0}")]
    ParseError(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Configuration error: {0}")]
    ConfigError(String),
}

pub type Result<T> = std::result::Result<T, CarsError>;

/// Convert 1-indexed line and 0-indexed column (from proc_macro2 spans) to byte offset.
pub fn line_col_to_byte_offset(content: &str, line: usize, column: usize) -> usize {
    let mut current_line = 1;
    let mut offset = 0;
    for (idx, ch) in content.char_indices() {
        if current_line == line {
            return (idx + column).min(content.len());
        }
        if ch == '\n' {
            current_line += 1;
            offset = idx + 1;
        }
    }
    if current_line == line {
        return (offset + column).min(content.len());
    }
    content.len()
}


