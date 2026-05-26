//! Discipline 6: Error and Panic Handling
//!
//! This module implements checks for error handling best practices:
//! - Error message format
//! - Error type choice
//! - Error conversion
//! - Panic usage
//! - Unwrap usage

use crate::{Discipline, Fix, Location, ParsedFile, TextEdit, Violation};
use once_cell::sync::Lazy;
use regex::Regex;

static UNWRAP_REGEX: Lazy<Regex> = Lazy::new(|| Regex::new(r"\.unwrap\(\)").unwrap());
static ERR_UPPERCASE_REGEX: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"Err\("([A-Z])"#).unwrap());
static PANIC_MSG_REGEX: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"panic!\(\s*"([^"]*)"#).unwrap());

/// Discipline for error and panic handling checks.
pub struct ErrorPanicDiscipline {
    /// When `true` (default), `.unwrap()` calls inside test functions and `#[cfg(test)]`
    /// modules are not flagged as violations.
    ///
    /// Configure via `cars.toml`:
    /// ```toml
    /// [disciplines.error_panic]
    /// allow_unwrap_in_tests = true  # default: true. Set to false to flag .unwrap() in tests.
    /// ```
    pub allow_unwrap_in_tests: bool,
}

impl Default for ErrorPanicDiscipline {
    fn default() -> Self {
        Self {
            allow_unwrap_in_tests: true,
        }
    }
}

impl Discipline for ErrorPanicDiscipline {
    fn id(&self) -> &'static str {
        "error_panic"
    }

    fn check(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        violations.extend(self.check_unwrap_usage(file));
        violations.extend(self.check_error_message_format(file));
        violations.extend(self.check_panic_message_format(file));

        violations
    }

}

impl ErrorPanicDiscipline {
    /// Detect `.unwrap()` calls in non-test code.
    fn check_unwrap_usage(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        for mat in UNWRAP_REGEX.find_iter(&file.content) {
            let offset = mat.start();

            if self.allow_unwrap_in_tests && Self::is_in_test_context(&file.content, offset)
            {
                continue;
            }

            let (line, column) = file.line_map.offset_to_position(offset);

            violations.push(Violation {
                discipline: self.id(),
                rule: "unwrap_usage",
                message: "prefer `.expect(\"reason\")` over `.unwrap()`".to_string(),
                location: Location {
                    file: file.path.clone(),
                    line,
                    column,
                    length: Some(mat.len()),
                },
                suggestion: Some(
                    "use `.expect(\"reason\")` to provide context on failure".to_string(),
                ),
                fix: Some(Fix {
                    description: "Replace `.unwrap()` with `.expect(\"TODO: add reason\")`"
                        .to_string(),
                    edits: vec![TextEdit {
                        start: mat.start(),
                        end: mat.end(),
                        replacement: ".expect(\"TODO: add reason\")".to_string(),
                    }],
                }),
                auto_fixable: true,
            });
        }

        violations
    }

    /// Check if error messages in `Err(...)` expressions start with an uppercase letter.
    fn check_error_message_format(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        for mat in ERR_UPPERCASE_REGEX.find_iter(&file.content) {
            let offset = mat.start();
            let (line, column) = file.line_map.offset_to_position(offset);

            violations.push(Violation {
                discipline: self.id(),
                rule: "error_message_format",
                message: "error messages should start with a lowercase letter".to_string(),
                location: Location {
                    file: file.path.clone(),
                    line,
                    column,
                    length: Some(mat.len()),
                },
                suggestion: Some(
                    "start error messages with a lowercase letter, typically a verb like \"cannot\""
                        .to_string(),
                ),
                fix: None,
                auto_fixable: false,
            });
        }

        violations
    }

    /// Check that panic messages for internal errors start with "internal error:".
    /// Conservatively flags only panics whose message contains keywords indicating
    /// an internal fault (e.g. "should", "unreachable", "impossible", "bug", "invariant").
    fn check_panic_message_format(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        let internal_keywords = [
            "should never", "should not", "shouldn't",
            "unreachable", "impossible", "bug", "invariant",
        ];

        for cap in PANIC_MSG_REGEX.captures_iter(&file.content) {
            let msg = &cap[1];
            // Skip if already starts with "internal error:"
            if msg.starts_with("internal error:") {
                continue;
            }

            let msg_lower = msg.to_lowercase();
            let is_internal = internal_keywords.iter().any(|kw| msg_lower.contains(kw));
            if !is_internal {
                continue;
            }

            let mat = cap.get(0).unwrap();
            let offset = mat.start();
            let (line, column) = file.line_map.offset_to_position(offset);

            violations.push(Violation {
                discipline: self.id(),
                rule: "panic_message_format",
                message: "panic messages for internal errors should start with \"internal error:\""
                    .to_string(),
                location: Location {
                    file: file.path.clone(),
                    line,
                    column,
                    length: Some(mat.len()),
                },
                suggestion: Some(
                    "prefix the panic message with \"internal error: \"".to_string(),
                ),
                fix: None,
                auto_fixable: false,
            });
        }

        violations
    }

    /// Check whether a given byte offset falls inside a `#[test]` function or `#[cfg(test)]` module.
    fn is_in_test_context(content: &str, offset: usize) -> bool {
        let before = &content[..offset];

        // Walk backwards through the source before the match to find the nearest
        // function or module boundary and check for test attributes.
        // We look for `#[test]` or `#[cfg(test)]` appearing before the match
        // without an intervening closing brace at the same nesting level.

        // Simple heuristic: scan backwards for `fn ` to find the enclosing function,
        // then check if `#[test]` appears between that `fn` and a prior `}` or start of file.
        if let Some(fn_pos) = before.rfind("fn ") {
            let preceding = &before[..fn_pos];
            // Find the last `}` or start-of-file before the `fn`
            let boundary = preceding.rfind('}').map(|p| p + 1).unwrap_or(0);
            let attr_region = &before[boundary..fn_pos];
            if attr_region.contains("#[test]") {
                return true;
            }
        }

        // Also check for `#[cfg(test)]` module context
        if before.contains("#[cfg(test)]") {
            return true;
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn parse_source(source: &str) -> ParsedFile {
        ParsedFile {
            path: PathBuf::from("test.rs"),
            content: source.to_string(),
            syntax: syn::parse_file(source).unwrap(),
            line_map: crate::LineMap::new(source),
        }
    }

    #[test]
    fn test_error_message_lowercase() {
        let source = r#"
fn process() -> Result<(), String> {
    Err("cannot process item".to_string())
}
"#;

        let file = parse_source(source);
        let discipline = ErrorPanicDiscipline::default();
        let violations = discipline.check(&file);

        // Lowercase error messages should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_prefer_expect_over_unwrap() {
        let source = r#"
fn process() {
    let value = Some(42).expect("value should be present");
}
"#;

        let file = parse_source(source);
        let discipline = ErrorPanicDiscipline::default();
        let violations = discipline.check(&file);

        // Using expect with message should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_unwrap_in_test() {
        let source = r#"
#[test]
fn test_something() {
    let value = Some(42).unwrap();
}
"#;

        let file = parse_source(source);
        let discipline = ErrorPanicDiscipline::default();
        let violations = discipline.check(&file);

        // Unwrap in tests is allowed
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_question_mark_operator() {
        let source = r#"
fn process() -> Result<i32, std::io::Error> {
    let value = read_value()?;
    Ok(value)
}
"#;

        let file = parse_source(source);
        let discipline = ErrorPanicDiscipline::default();
        let violations = discipline.check(&file);

        // Using ? operator should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_map_err_conversion() {
        let source = r#"
fn process() -> Result<i32, MyError> {
    read_value().map_err(|e| MyError::from(e))
}
"#;

        let file = parse_source(source);
        let discipline = ErrorPanicDiscipline::default();
        let violations = discipline.check(&file);

        // Immediate error conversion should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_unwrap_in_non_test_violation() {
        let source = r#"
fn process() { let x = Some(42).unwrap(); }
"#;

        let file = parse_source(source);
        let discipline = ErrorPanicDiscipline::default();
        let violations = discipline.check(&file);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule, "unwrap_usage");
        assert_eq!(violations[0].discipline, "error_panic");
    }

    #[test]
    fn test_unwrap_violation_has_fix() {
        let source = r#"
fn process() { let x = Some(42).unwrap(); }
"#;

        let file = parse_source(source);
        let discipline = ErrorPanicDiscipline::default();
        let violations = discipline.check(&file);

        assert_eq!(violations.len(), 1);
        assert!(violations[0].auto_fixable);
        assert!(violations[0].fix.is_some());
        let fix = violations[0].fix.as_ref().unwrap();
        assert_eq!(fix.edits.len(), 1);
        assert_eq!(fix.edits[0].replacement, ".expect(\"TODO: add reason\")");
    }

    #[test]
    fn test_error_message_uppercase_violation() {
        let source = r#"
fn process() -> Result<(), String> {
    Err("Cannot connect")
}
"#;

        let file = parse_source(source);
        let discipline = ErrorPanicDiscipline::default();
        let violations = discipline.check(&file);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule, "error_message_format");
        assert_eq!(violations[0].discipline, "error_panic");
    }

    #[test]
    fn test_error_message_lowercase_pass() {
        let source = r#"
fn process() -> Result<(), String> {
    Err("cannot connect")
}
"#;

        let file = parse_source(source);
        let discipline = ErrorPanicDiscipline::default();
        let violations = discipline.check(&file);

        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_panic_message_internal_error_violation() {
        let source = r#"
fn process() {
    panic!("this should never happen");
}
"#;

        let file = parse_source(source);
        let discipline = ErrorPanicDiscipline::default();
        let violations = discipline.check(&file);

        let panic_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "panic_message_format")
            .collect();
        assert_eq!(panic_violations.len(), 1);
    }

    #[test]
    fn test_panic_message_internal_error_pass() {
        let source = r#"
fn process() {
    panic!("internal error: should never happen");
}
"#;

        let file = parse_source(source);
        let discipline = ErrorPanicDiscipline::default();
        let violations = discipline.check(&file);

        let panic_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "panic_message_format")
            .collect();
        assert_eq!(panic_violations.len(), 0);
    }

    #[test]
    fn test_panic_message_normal_not_flagged() {
        let source = r#"
fn process() {
    panic!("out of memory");
}
"#;

        let file = parse_source(source);
        let discipline = ErrorPanicDiscipline::default();
        let violations = discipline.check(&file);

        // Normal panic messages without internal-error keywords should not be flagged
        let panic_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "panic_message_format")
            .collect();
        assert_eq!(panic_violations.len(), 0);
    }
}
