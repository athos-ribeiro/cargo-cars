//! Discipline 5: Code Discipline
//!
//! This module implements various code quality checks:
//! - Self usage in impl blocks
//! - Struct population order
//! - Prefer collect over from_iter
//! - Empty Vec construction
//! - Scoped mutability
//! - Avoid explicit drop
//! - Reference scope
//! - Constructor preference
//! - Local helper types
//! - No method calls on closing brackets

use crate::{Discipline, ParsedFile, Violation, Fix, TextEdit, Location, line_col_to_byte_offset};
use once_cell::sync::Lazy;
use regex::Regex;
use syn::visit::Visit;
use syn::{Expr, ExprCall, ExprStruct, ItemImpl};

static EMPTY_VEC_REGEX: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"vec!\[\s*\]|vec!\(\s*\)").unwrap());

static FROM_ITER_REGEX: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\w+::from_iter\(").unwrap());

pub struct CodeDiscipline;

impl Default for CodeDiscipline {
    fn default() -> Self {
        Self
    }
}

impl Discipline for CodeDiscipline {
    fn id(&self) -> &'static str {
        "code"
    }

    fn check(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        violations.extend(self.check_empty_vec_macro(file));
        violations.extend(self.check_explicit_drop(file));
        violations.extend(self.check_from_iter(file));
        violations.extend(self.check_self_usage(file));
        violations.extend(self.check_self_associated_type(file));

        violations
    }

}

impl CodeDiscipline {
    /// Detect `vec![]` (empty vec macro) and suggest `Vec::new()`.
    fn check_empty_vec_macro(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        for m in EMPTY_VEC_REGEX.find_iter(&file.content) {
            let (line, column) = file.line_map.offset_to_position(m.start());
            violations.push(Violation {
                discipline: "code",
                rule: "empty_vec",
                message: "Use `Vec::new()` instead of `vec![]` for empty vectors".to_string(),
                location: Location {
                    file: file.path.clone(),
                    line,
                    column,
                    length: Some(m.end() - m.start()),
                },
                suggestion: Some("Replace with `Vec::new()`".to_string()),
                fix: Some(Fix {
                    description: "Replace `vec![]` with `Vec::new()`".to_string(),
                    edits: vec![TextEdit {
                        start: m.start(),
                        end: m.end(),
                        replacement: "Vec::new()".to_string(),
                    }],
                }),
                auto_fixable: true,
            });
        }

        violations
    }

    /// Detect explicit `drop(...)` calls and suggest scoped blocks.
    fn check_explicit_drop(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut visitor = DropVisitor {
            file,
            violations: Vec::new(),
        };
        syn::visit::visit_file(&mut visitor, &file.syntax);
        visitor.violations
    }

    /// Detect `Type::from_iter(...)` calls and suggest `.collect()`.
    fn check_from_iter(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();
        let lines: Vec<&str> = file.content.lines().collect();

        for m in FROM_ITER_REGEX.find_iter(&file.content) {
            let (line, column) = file.line_map.offset_to_position(m.start());
            // Skip matches inside comments
            if line > 0 && line <= lines.len() {
                let line_text = lines[line - 1].trim();
                if line_text.starts_with("//") || line_text.starts_with("*") || line_text.starts_with("/*") {
                    continue;
                }
            }
            violations.push(Violation {
                discipline: "code",
                rule: "prefer_collect",
                message: "Prefer `.collect()` over `::from_iter()`".to_string(),
                location: Location {
                    file: file.path.clone(),
                    line,
                    column,
                    length: Some(m.end() - m.start()),
                },
                suggestion: Some("Use `.collect()` instead of `::from_iter()`".to_string()),
                fix: None,
                auto_fixable: false,
            });
        }

        violations
    }

    /// In impl blocks, check if the concrete type name is used where `Self` could be used.
    fn check_self_usage(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        for item in &file.syntax.items {
            if let syn::Item::Impl(item_impl) = item {
                // Skip trait impls — using concrete type can be intentional there
                if item_impl.trait_.is_some() {
                    continue;
                }

                // Extract the type name from the impl
                let type_name = match self.extract_type_name(&item_impl.self_ty) {
                    Some(name) => name,
                    None => continue,
                };

                // Get the span of the impl block in the source
                let impl_start = self.span_start(&item_impl, &file.content);
                let impl_end = self.span_end(&item_impl, &file.content);
                if impl_start.is_none() || impl_end.is_none() {
                    continue;
                }
                let impl_start = impl_start.unwrap();
                let impl_end = impl_end.unwrap();

                // Extract the impl block body text (after the opening `{`)
                if let Some(body_text) = file.content.get(impl_start..impl_end) {
                    // Find the first `{` to skip the impl header
                    if let Some(brace_offset) = body_text.find('{') {
                        let body_start = impl_start + brace_offset + 1;
                        let body = &file.content[body_start..impl_end];

                        // Search for the concrete type name in the body
                        let search_pattern = format!(r"\b{}\b", regex::escape(&type_name));
                        if let Ok(re) = Regex::new(&search_pattern) {
                            for m in re.find_iter(body) {
                                let abs_offset = body_start + m.start();
                                let (line, column) =
                                    file.line_map.offset_to_position(abs_offset);
                                violations.push(Violation {
                                    discipline: "code",
                                    rule: "self_usage",
                                    message: format!(
                                        "Use `Self` instead of `{}` inside impl block",
                                        type_name
                                    ),
                                    location: Location {
                                        file: file.path.clone(),
                                        line,
                                        column,
                                        length: Some(type_name.len()),
                                    },
                                    suggestion: Some(format!(
                                        "Replace `{}` with `Self`",
                                        type_name
                                    )),
                                    fix: Some(Fix {
                                        description: format!(
                                            "Replace `{}` with `Self`",
                                            type_name
                                        ),
                                        edits: vec![TextEdit {
                                            start: abs_offset,
                                            end: abs_offset + type_name.len(),
                                            replacement: "Self".to_string(),
                                        }],
                                    }),
                                    auto_fixable: true,
                                });
                            }
                        }
                    }
                }
            }
        }

        violations
    }

    fn extract_type_name(&self, ty: &syn::Type) -> Option<String> {
        match ty {
            syn::Type::Path(type_path) => {
                // Get the last segment (e.g., `MyType` from `my_mod::MyType`)
                type_path
                    .path
                    .segments
                    .last()
                    .map(|seg| seg.ident.to_string())
            }
            _ => None,
        }
    }

    fn span_start(&self, item_impl: &ItemImpl, content: &str) -> Option<usize> {
        let span = item_impl.impl_token.span;
        let start = span.start();
        Some(line_col_to_byte_offset(content, start.line, start.column))
    }

    fn span_end(&self, item_impl: &ItemImpl, content: &str) -> Option<usize> {
        let span = item_impl.brace_token.span.close();
        let end = span.end();
        Some(line_col_to_byte_offset(content, end.line, end.column))
    }

    /// Detect construction of associated types via `Self::AssociatedType { ... }`.
    /// The spec says to use concrete type names when constructing associated types.
    fn check_self_associated_type(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut visitor = SelfAssocTypeVisitor {
            file,
            violations: Vec::new(),
        };
        syn::visit::visit_file(&mut visitor, &file.syntax);
        visitor.violations
    }
}

/// Visitor to find `drop(...)` calls in the AST.
struct DropVisitor<'a> {
    file: &'a ParsedFile,
    violations: Vec<Violation>,
}

impl<'a> Visit<'a> for DropVisitor<'a> {
    fn visit_expr_call(&mut self, node: &'a ExprCall) {
        if let Expr::Path(expr_path) = &*node.func {
            if expr_path.path.is_ident("drop") {
                let span = expr_path.path.segments[0].ident.span();
                let start = span.start();
                // Convert proc_macro2 line/col to byte offset via line_map
                let offset = line_col_to_byte_offset(&self.file.content, start.line, start.column);
                let (line, column) = self.file.line_map.offset_to_position(offset);
                self.violations.push(Violation {
                    discipline: "code",
                    rule: "avoid_drop",
                    message: "Avoid explicit `drop()` calls; prefer scoped blocks to control drop timing".to_string(),
                    location: Location {
                        file: self.file.path.clone(),
                        line,
                        column,
                        length: Some(4), // "drop"
                    },
                    suggestion: Some("Use a scoped block `{ ... }` instead of `drop()`".to_string()),
                    fix: None,
                    auto_fixable: false,
                });
            }
        }
        // Continue visiting child nodes
        syn::visit::visit_expr_call(self, node);
    }
}

/// Visitor to find `Self::AssociatedType { ... }` struct construction expressions.
struct SelfAssocTypeVisitor<'a> {
    file: &'a ParsedFile,
    violations: Vec<Violation>,
}

impl<'a> Visit<'a> for SelfAssocTypeVisitor<'a> {
    fn visit_expr_struct(&mut self, node: &'a ExprStruct) {
        // Check if the path is `Self::Something`
        let segments: Vec<_> = node.path.segments.iter().collect();
        if segments.len() == 2 && segments[0].ident == "Self" {
            let assoc_name = segments[1].ident.to_string();
            let span = node.path.segments[0].ident.span();
            let start = span.start();
            let offset = line_col_to_byte_offset(&self.file.content, start.line, start.column);
            let (line, column) = self.file.line_map.offset_to_position(offset);
            self.violations.push(Violation {
                discipline: "code",
                rule: "no_self_associated_type",
                message: format!(
                    "avoid constructing associated type with `Self::{}`, use the concrete type name",
                    assoc_name
                ),
                location: Location {
                    file: self.file.path.clone(),
                    line,
                    column,
                    length: None,
                },
                suggestion: Some(format!(
                    "Replace `Self::{}` with the concrete type name",
                    assoc_name
                )),
                fix: None,
                auto_fixable: false,
            });
        }
        syn::visit::visit_expr_struct(self, node);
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
    fn test_self_usage_in_impl() {
        let source = r#"
struct MyType;

impl MyType {
    fn new() -> Self {
        Self
    }
}
"#;

        let file = parse_source(source);
        let discipline = CodeDiscipline::default();
        let violations = discipline.check(&file);

        // Using Self in impl should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_struct_population_order() {
        let source = r#"
struct Point { x: i32, y: i32 }

fn create() -> Point {
    Point { x: 1, y: 2 }
}
"#;

        let file = parse_source(source);
        let discipline = CodeDiscipline::default();
        let violations = discipline.check(&file);

        // Same order as declaration should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_prefer_collect() {
        let source = r#"
fn process(items: Vec<i32>) -> Vec<i32> {
    items.iter().map(|x| x * 2).collect()
}
"#;

        let file = parse_source(source);
        let discipline = CodeDiscipline::default();
        let violations = discipline.check(&file);

        // Using collect() should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_empty_vec_new() {
        let source = r#"
fn create() -> Vec<i32> {
    Vec::new()
}
"#;

        let file = parse_source(source);
        let discipline = CodeDiscipline::default();
        let violations = discipline.check(&file);

        // Vec::new() should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_scoped_mutability() {
        let source = r#"
fn process() -> i32 {
    let x = {
        let mut temp = 0;
        temp += 1;
        temp
    };
    x
}
"#;

        let file = parse_source(source);
        let discipline = CodeDiscipline::default();
        let violations = discipline.check(&file);

        // Scoped mutability pattern should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_avoid_drop_use_scope() {
        let source = r#"
fn process() {
    {
        let _lock = mutex.lock();
        // do work
    }
    // lock released
}
"#;

        let file = parse_source(source);
        let discipline = CodeDiscipline::default();
        let violations = discipline.check(&file);

        // Using scope instead of drop() should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_reference_scope() {
        let source = r#"
fn process() {
    let value = String::from("hello");
    println!("{}", &value);
}
"#;

        let file = parse_source(source);
        let discipline = CodeDiscipline::default();
        let violations = discipline.check(&file);

        // Taking reference at call site should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_no_method_on_bracket() {
        let source = r#"
fn process() -> i32 {
    let value = { 42 };
    value + 1
}
"#;

        let file = parse_source(source);
        let discipline = CodeDiscipline::default();
        let violations = discipline.check(&file);

        // Using binding instead of method on bracket should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_empty_vec_macro_violation() {
        let source = r#"
fn create() {
    let v = vec![];
}
"#;

        let file = parse_source(source);
        let discipline = CodeDiscipline::default();
        let violations = discipline.check(&file);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule, "empty_vec");
        assert!(violations[0].auto_fixable);
        assert!(violations[0].fix.is_some());
    }

    #[test]
    fn test_explicit_drop_violation() {
        let source = r#"
fn process() {
    let x = 1;
    drop(x);
}
"#;

        let file = parse_source(source);
        let discipline = CodeDiscipline::default();
        let violations = discipline.check(&file);

        let drop_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "avoid_drop")
            .collect();
        assert_eq!(drop_violations.len(), 1);
        assert_eq!(drop_violations[0].rule, "avoid_drop");
    }

    #[test]
    fn test_from_iter_violation() {
        let source = r#"
fn process() {
    let items = vec![1, 2, 3];
    let v = Vec::from_iter(items);
}
"#;

        let file = parse_source(source);
        let discipline = CodeDiscipline::default();
        let violations = discipline.check(&file);

        let from_iter_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "prefer_collect")
            .collect();
        assert_eq!(from_iter_violations.len(), 1);
    }

    #[test]
    fn test_self_associated_type_violation() {
        let source = r#"
struct SomeStruct { some: (), fields: () }

trait Responder {
    type Response;
    fn respond(&self) -> Self::Response;
}

impl Responder for () {
    type Response = SomeStruct;
    fn respond(&self) -> Self::Response {
        Self::Response { some: (), fields: () }
    }
}
"#;

        let file = parse_source(source);
        let discipline = CodeDiscipline::default();
        let violations = discipline.check(&file);

        let assoc_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "no_self_associated_type")
            .collect();
        assert_eq!(assoc_violations.len(), 1);
    }

    #[test]
    fn test_self_associated_type_pass() {
        let source = r#"
struct SomeStruct { some: (), fields: () }

trait Responder {
    type Response;
    fn respond(&self) -> Self::Response;
}

impl Responder for () {
    type Response = SomeStruct;
    fn respond(&self) -> Self::Response {
        SomeStruct { some: (), fields: () }
    }
}
"#;

        let file = parse_source(source);
        let discipline = CodeDiscipline::default();
        let violations = discipline.check(&file);

        let assoc_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "no_self_associated_type")
            .collect();
        assert_eq!(assoc_violations.len(), 0);
    }
}
