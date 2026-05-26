//! Discipline 9: Unsafe Code
//!
//! This module implements checks for unsafe code best practices:
//! - Minimize unsafe blocks
//! - Document preconditions with SAFETY comments
//! - Document unsafe functions with # Safety sections

use crate::{Discipline, Location, ParsedFile, Violation};
use syn::visit::Visit;

pub struct UnsafeDiscipline;

const MAX_UNSAFE_BLOCK_LINES: usize = 10;

impl Default for UnsafeDiscipline {
    fn default() -> Self {
        Self
    }
}

impl Discipline for UnsafeDiscipline {
    fn id(&self) -> &'static str {
        "unsafe_code"
    }

    fn check(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        violations.extend(self.check_safety_comments(file));
        violations.extend(self.check_unsafe_fn_docs(file));
        violations.extend(self.check_large_unsafe_blocks(file));

        violations
    }

}

struct UnsafeBlockVisitor<'a> {
    file: &'a ParsedFile,
    violations: Vec<Violation>,
}

impl<'ast, 'a> Visit<'ast> for UnsafeBlockVisitor<'a> {
    fn visit_expr_unsafe(&mut self, node: &'ast syn::ExprUnsafe) {
        let span = node.unsafe_token.span;
        let start_line = span.start().line; // 1-indexed

        let lines: Vec<&str> = self.file.content.lines().collect();

        // Look at lines above the unsafe keyword for a // SAFETY: comment
        let mut found_safety = false;
        if start_line >= 2 {
            // Check lines immediately preceding the unsafe block
            for i in (0..start_line - 1).rev() {
                let trimmed = lines[i].trim();
                if trimmed.contains("// SAFETY:") {
                    found_safety = true;
                    break;
                }
                // Stop searching if we hit a non-comment, non-empty line
                if !trimmed.is_empty() && !trimmed.starts_with("//") {
                    break;
                }
                // Stop at empty lines
                if trimmed.is_empty() {
                    break;
                }
            }
        }

        if !found_safety {
            self.violations.push(Violation {
                discipline: "unsafe_code",
                rule: "safety_comment",
                message: "Unsafe block is missing a `// SAFETY:` comment".to_string(),
                location: Location {
                    file: self.file.path.clone(),
                    line: start_line,
                    column: 1,
                    length: None,
                },
                suggestion: Some(
                    "Add a `// SAFETY: <reason>` comment before the unsafe block".to_string(),
                ),
                fix: None,
                auto_fixable: false,
            });
        }

        syn::visit::visit_expr_unsafe(self, node);
    }
}

struct UnsafeFnVisitor<'a> {
    file: &'a ParsedFile,
    violations: Vec<Violation>,
}

impl<'ast, 'a> Visit<'ast> for UnsafeFnVisitor<'a> {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        if node.sig.unsafety.is_some() {
            // Check doc attributes for # Safety section
            let has_safety_doc = node.attrs.iter().any(|attr| {
                if let syn::Meta::NameValue(meta) = &attr.meta {
                    if meta.path.is_ident("doc") {
                        if let syn::Expr::Lit(expr_lit) = &meta.value {
                            if let syn::Lit::Str(lit) = &expr_lit.lit {
                                return lit.value().contains("# Safety");
                            }
                        }
                    }
                }
                false
            });

            if !has_safety_doc {
                let start_line = node.sig.fn_token.span.start().line;
                self.violations.push(Violation {
                    discipline: "unsafe_code",
                    rule: "unsafe_fn_docs",
                    message: "Unsafe function is missing a `# Safety` section in its documentation"
                        .to_string(),
                    location: Location {
                        file: self.file.path.clone(),
                        line: start_line,
                        column: 1,
                        length: None,
                    },
                    suggestion: Some(
                        "Add a `/// # Safety` doc comment documenting the safety requirements"
                            .to_string(),
                    ),
                    fix: None,
                    auto_fixable: false,
                });
            }
        }

        syn::visit::visit_item_fn(self, node);
    }
}

struct LargeUnsafeBlockVisitor<'a> {
    file: &'a ParsedFile,
    max_lines: usize,
    violations: Vec<Violation>,
}

impl<'ast, 'a> Visit<'ast> for LargeUnsafeBlockVisitor<'a> {
    fn visit_expr_unsafe(&mut self, node: &'ast syn::ExprUnsafe) {
        let start_line = node.unsafe_token.span.start().line;
        let end_line = node.block.brace_token.span.close().end().line;
        let block_lines = end_line.saturating_sub(start_line) + 1;

        if block_lines > self.max_lines {
            self.violations.push(Violation {
                discipline: "unsafe_code",
                rule: "large_unsafe_block",
                message: format!(
                    "Unsafe block is {} lines long (max {})",
                    block_lines, self.max_lines
                ),
                location: Location {
                    file: self.file.path.clone(),
                    line: start_line,
                    column: 1,
                    length: None,
                },
                suggestion: Some(
                    "Break the unsafe block into smaller, focused unsafe blocks".to_string(),
                ),
                fix: None,
                auto_fixable: false,
            });
        }

        syn::visit::visit_expr_unsafe(self, node);
    }
}

impl UnsafeDiscipline {
    fn check_safety_comments(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut visitor = UnsafeBlockVisitor {
            file,
            violations: Vec::new(),
        };
        visitor.visit_file(&file.syntax);
        visitor.violations
    }

    fn check_unsafe_fn_docs(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut visitor = UnsafeFnVisitor {
            file,
            violations: Vec::new(),
        };
        visitor.visit_file(&file.syntax);
        visitor.violations
    }

    fn check_large_unsafe_blocks(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut visitor = LargeUnsafeBlockVisitor {
            file,
            max_lines: MAX_UNSAFE_BLOCK_LINES,
            violations: Vec::new(),
        };
        visitor.visit_file(&file.syntax);
        visitor.violations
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
    fn test_unsafe_with_safety_comment() {
        let source = r#"
fn process() {
    // SAFETY: ptr is valid and aligned
    unsafe {
        *ptr = 42;
    }
}
"#;

        let file = parse_source(source);
        let discipline = UnsafeDiscipline::default();
        let violations = discipline.check(&file);

        // Unsafe with SAFETY comment should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_minimal_unsafe_block() {
        let source = r#"
fn process() {
    let x = safe_operation();
    // SAFETY: ptr is valid
    unsafe {
        *ptr = x;
    }
    let y = another_safe_operation();
}
"#;

        let file = parse_source(source);
        let discipline = UnsafeDiscipline::default();
        let violations = discipline.check(&file);

        // Minimal unsafe scope should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_unsafe_fn_documented() {
        let source = r#"
/// # Safety
/// Caller must ensure ptr is valid and aligned
unsafe fn write_ptr(ptr: *mut i32, value: i32) {
    *ptr = value;
}
"#;

        let file = parse_source(source);
        let discipline = UnsafeDiscipline::default();
        let violations = discipline.check(&file);

        // Documented unsafe fn should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_unsafe_without_safety_comment_violation() {
        let source = r#"
fn process(ptr: *mut i32) {
    unsafe { *ptr = 42; }
}
"#;

        let file = parse_source(source);
        let discipline = UnsafeDiscipline::default();
        let violations = discipline.check(&file);

        let safety_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "safety_comment")
            .collect();
        assert_eq!(safety_violations.len(), 1);
        assert!(safety_violations[0].message.contains("SAFETY"));
    }

    #[test]
    fn test_unsafe_fn_without_docs_violation() {
        let source = r#"
unsafe fn foo() {}
"#;

        let file = parse_source(source);
        let discipline = UnsafeDiscipline::default();
        let violations = discipline.check(&file);

        let fn_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "unsafe_fn_docs")
            .collect();
        assert_eq!(fn_violations.len(), 1);
        assert!(fn_violations[0].message.contains("# Safety"));
    }

    #[test]
    fn test_large_unsafe_block_violation() {
        let source = r#"
fn process(ptr: *mut i32) {
    // SAFETY: ptr is valid
    unsafe {
        let a = 1;
        let b = 2;
        let c = 3;
        let d = 4;
        let e = 5;
        let f = 6;
        let g = 7;
        let h = 8;
        let i = 9;
        let j = 10;
        let k = 11;
        *ptr = a + b + c + d + e + f + g + h + i + j + k;
    }
}
"#;

        let file = parse_source(source);
        let discipline = UnsafeDiscipline::default();
        let violations = discipline.check(&file);

        let large_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "large_unsafe_block")
            .collect();
        assert_eq!(large_violations.len(), 1);
        assert!(large_violations[0].message.contains("lines long"));
    }
}
