//! Discipline 10: Structural Discipline
//!
//! This module implements checks for project structure best practices:
//! - mod.rs structure (only declarations)
//! - Use mod.rs for module roots
//! - Error/Result location

use crate::{Discipline, Location, ParsedFile, Violation};
use syn::Item;

pub struct StructuralDiscipline;

const ENFORCE_MOD_RS: bool = true;

impl Default for StructuralDiscipline {
    fn default() -> Self {
        Self
    }
}

impl StructuralDiscipline {
    fn is_mod_rs(&self, file: &ParsedFile) -> bool {
        let path_str = file.path.to_string_lossy();
        path_str.ends_with("mod.rs")
    }

    fn is_lib_rs(&self, file: &ParsedFile) -> bool {
        let path_str = file.path.to_string_lossy();
        path_str.ends_with("lib.rs")
    }

    /// Check that mod.rs files only contain module declarations, use statements,
    /// extern crate, and macro invocations (e.g. cfg attributes).
    /// lib.rs additionally allows type aliases, enums, and structs (for Error types).
    fn check_mod_rs_structure(&self, file: &ParsedFile) -> Vec<Violation> {
        if !ENFORCE_MOD_RS {
            return Vec::new();
        }

        let is_mod = self.is_mod_rs(file);
        let is_lib = self.is_lib_rs(file);

        if !is_mod && !is_lib {
            return Vec::new();
        }

        let mut violations = Vec::new();

        for item in &file.syntax.items {
            let allowed = match item {
                Item::Use(_) => true,
                Item::ExternCrate(_) => true,
                Item::Macro(_) => true,
                Item::Mod(m) => {
                    // Only declaration form (no body / no braces) is allowed
                    m.content.is_none()
                }
                // lib.rs gets extra allowances
                Item::Type(_) if is_lib => true,
                Item::Enum(_) if is_lib => true,
                Item::Struct(_) if is_lib => true,
                _ => false,
            };

            if !allowed {
                let span = match item {
                    Item::Fn(f) => f.sig.ident.span(),
                    Item::Struct(s) => s.ident.span(),
                    Item::Enum(e) => e.ident.span(),
                    Item::Impl(i) => i.impl_token.span,
                    Item::Trait(t) => t.ident.span(),
                    Item::Const(c) => c.ident.span(),
                    Item::Static(s) => s.ident.span(),
                    Item::Type(t) => t.ident.span(),
                    Item::Mod(m) => m.ident.span(),
                    _ => proc_macro2::Span::call_site(),
                };
                let start = span.start();
                let kind = match item {
                    Item::Fn(_) => "function definition",
                    Item::Struct(_) => "struct definition",
                    Item::Enum(_) => "enum definition",
                    Item::Impl(_) => "impl block",
                    Item::Trait(_) => "trait definition",
                    Item::Const(_) => "const definition",
                    Item::Static(_) => "static definition",
                    Item::Type(_) => "type alias",
                    Item::Mod(_) => "module with body",
                    _ => "item",
                };
                let file_type = if is_lib { "lib.rs" } else { "mod.rs" };
                violations.push(Violation {
                    discipline: "structural",
                    rule: "mod_rs_structure",
                    message: format!(
                        "{} should not contain {}; move it to a submodule",
                        file_type, kind
                    ),
                    location: Location {
                        file: file.path.clone(),
                        line: start.line,
                        column: start.column + 1,
                        length: None,
                    },
                    suggestion: Some(format!(
                        "Move this {} to a dedicated submodule",
                        kind
                    )),
                    fix: None,
                    auto_fixable: false,
                });
            }
        }

        violations
    }

    /// Check that Error enums and Result type aliases are defined in lib.rs,
    /// not in other files. Only applies to files within a recognizable crate
    /// source directory (i.e., path contains a directory separator).
    fn check_error_location(&self, file: &ParsedFile) -> Vec<Violation> {
        // If this IS lib.rs, it's the right place — no violations.
        if self.is_lib_rs(file) {
            return Vec::new();
        }

        // Only apply this check to files that appear to be part of a crate
        // (i.e., have a directory component in their path).
        let path_str = file.path.to_string_lossy();
        if !path_str.contains('/') && !path_str.contains('\\') {
            return Vec::new();
        }

        let mut violations = Vec::new();

        for item in &file.syntax.items {
            match item {
                Item::Enum(e) if e.ident == "Error" => {
                    let start = e.ident.span().start();
                    violations.push(Violation {
                        discipline: "structural",
                        rule: "error_location",
                        message: "Error enum should be defined in lib.rs, not here".to_string(),
                        location: Location {
                            file: file.path.clone(),
                            line: start.line,
                            column: start.column + 1,
                            length: Some(5),
                        },
                        suggestion: Some(
                            "Move the Error enum to lib.rs".to_string(),
                        ),
                        fix: None,
                        auto_fixable: false,
                    });
                }
                Item::Type(t) if t.ident == "Result" => {
                    let start = t.ident.span().start();
                    violations.push(Violation {
                        discipline: "structural",
                        rule: "error_location",
                        message: "Result type alias should be defined in lib.rs, not here"
                            .to_string(),
                        location: Location {
                            file: file.path.clone(),
                            line: start.line,
                            column: start.column + 1,
                            length: Some(6),
                        },
                        suggestion: Some(
                            "Move the Result type alias to lib.rs".to_string(),
                        ),
                        fix: None,
                        auto_fixable: false,
                    });
                }
                _ => {}
            }
        }

        violations
    }

    /// Check if a file uses the `foo.rs` + `foo/` pattern instead of `foo/mod.rs`.
    fn check_prefer_mod_rs(&self, file: &ParsedFile) -> Vec<Violation> {
        let path = &file.path;

        // Only applies to .rs files that are not mod.rs, lib.rs, or main.rs
        let file_name = match path.file_name().and_then(|n| n.to_str()) {
            Some(name) => name,
            None => return Vec::new(),
        };

        if file_name == "mod.rs" || file_name == "lib.rs" || file_name == "main.rs" {
            return Vec::new();
        }

        if !file_name.ends_with(".rs") {
            return Vec::new();
        }

        // Check if a sibling directory with the same stem exists
        let stem = &file_name[..file_name.len() - 3]; // strip ".rs"
        if let Some(parent) = path.parent() {
            let sibling_dir = parent.join(stem);
            if sibling_dir.is_dir() {
                return vec![Violation {
                    discipline: "structural",
                    rule: "prefer_mod_rs",
                    message: format!(
                        "prefer `{}/mod.rs` over `{}.rs` alongside a `{}/` directory",
                        stem, stem, stem
                    ),
                    location: Location {
                        file: file.path.clone(),
                        line: 1,
                        column: 1,
                        length: None,
                    },
                    suggestion: Some(format!(
                        "Rename `{}.rs` to `{}/mod.rs`",
                        stem, stem
                    )),
                    fix: None,
                    auto_fixable: false,
                }];
            }
        }

        Vec::new()
    }
}

impl Discipline for StructuralDiscipline {
    fn id(&self) -> &'static str {
        "structural"
    }

    fn check(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();
        violations.extend(self.check_mod_rs_structure(file));
        violations.extend(self.check_error_location(file));
        violations.extend(self.check_prefer_mod_rs(file));
        violations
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

    fn parse_source_with_path(source: &str, path: &str) -> ParsedFile {
        ParsedFile {
            path: PathBuf::from(path),
            content: source.to_string(),
            syntax: syn::parse_file(source).unwrap(),
            line_map: crate::LineMap::new(source),
        }
    }

    #[test]
    fn test_mod_rs_only_declarations() {
        let source = r#"
pub mod submodule;
pub mod another;

use crate::config::Config;
"#;

        let file = parse_source(source);
        let discipline = StructuralDiscipline::default();
        let violations = discipline.check(&file);

        // mod.rs with only declarations should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_error_in_lib_rs() {
        let source = r#"
pub mod config;

pub type Result<T> = std::result::Result<T, Error>;

pub enum Error {
    Io(std::io::Error),
}
"#;

        let file = parse_source(source);
        let discipline = StructuralDiscipline::default();
        let violations = discipline.check(&file);

        // Error/Result in lib.rs should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_mod_rs_with_function_violation() {
        let source = r#"
pub mod submodule;

fn foo() {}
"#;

        let file = parse_source_with_path(source, "src/mod.rs");
        let discipline = StructuralDiscipline::default();
        let violations = discipline.check(&file);

        assert!(!violations.is_empty(), "Expected violation for function in mod.rs");
        assert_eq!(violations[0].rule, "mod_rs_structure");
        assert!(violations[0].message.contains("function definition"));
    }

    #[test]
    fn test_non_lib_error_definition_violation() {
        let source = r#"
pub enum Error {}
"#;

        let file = parse_source_with_path(source, "src/other.rs");
        let discipline = StructuralDiscipline::default();
        let violations = discipline.check(&file);

        assert!(!violations.is_empty(), "Expected violation for Error in non-lib.rs");
        assert_eq!(violations[0].rule, "error_location");
        assert!(violations[0].message.contains("Error enum"));
    }

    #[test]
    fn test_lib_rs_with_error_pass() {
        let source = r#"
pub mod config;

pub enum Error {
    Io(std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
"#;

        let file = parse_source_with_path(source, "src/lib.rs");
        let discipline = StructuralDiscipline::default();
        let violations = discipline.check(&file);

        assert_eq!(violations.len(), 0, "Error in lib.rs should not produce violations");
    }

    #[test]
    fn test_prefer_mod_rs_no_sibling_dir() {
        // File foo.rs without a sibling foo/ directory should pass
        let source = "fn main() {}";
        let file = parse_source_with_path(source, "/tmp/nonexistent_dir_xyz/foo.rs");
        let discipline = StructuralDiscipline::default();
        let violations = discipline.check(&file);
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_prefer_mod_rs_mod_rs_is_fine() {
        let source = "pub mod sub;";
        let file = parse_source_with_path(source, "src/mymod/mod.rs");
        let discipline = StructuralDiscipline::default();
        let violations = discipline.check(&file);
        // mod.rs itself should never trigger prefer_mod_rs
        assert!(violations.iter().all(|v| v.rule != "prefer_mod_rs"));
    }
}
