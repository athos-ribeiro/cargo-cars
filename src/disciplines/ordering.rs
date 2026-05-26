//! Discipline 8: Ordering Discipline
//!
//! This module implements checks for ordering best practices:
//! - Definition ordering
//! - Impl placement
//! - Derive ordering
//! - Declaration ordering
//! - Field ordering

use crate::{Discipline, ParsedFile, Violation, Fix, TextEdit, Location, line_col_to_byte_offset};
use syn::{Item, Visibility, Fields};
use syn::spanned::Spanned;
use syn::visit::Visit;

const STDLIB_TRAITS: &[&str] = &[
    "Clone", "Copy", "Debug", "Default", "Eq", "Hash", "Ord", "PartialEq", "PartialOrd",
];

pub struct OrderingDiscipline;

impl Default for OrderingDiscipline {
    fn default() -> Self {
        Self
    }
}

impl Discipline for OrderingDiscipline {
    fn id(&self) -> &'static str {
        "ordering"
    }

    fn check(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        violations.extend(self.check_derive_order(file));
        violations.extend(self.check_field_visibility_order(file));
        violations.extend(self.check_definition_order(file));
        violations.extend(self.check_declaration_order(file));
        violations.extend(self.check_impl_block_order(file));

        violations
    }

}

fn is_stdlib_trait(name: &str) -> bool {
    STDLIB_TRAITS.contains(&name)
}

fn sorted_derive_list(traits: &[String]) -> Vec<String> {
    let has_copy = traits.iter().any(|t| t == "Copy");
    let mut stdlib: Vec<String> = traits
        .iter()
        .filter(|t| *t != "Copy" && is_stdlib_trait(t))
        .cloned()
        .collect();
    stdlib.sort();

    let mut third_party: Vec<String> = traits
        .iter()
        .filter(|t| *t != "Copy" && !is_stdlib_trait(t))
        .cloned()
        .collect();
    third_party.sort();

    let mut result = Vec::new();
    if has_copy {
        result.push("Copy".to_string());
    }
    result.extend(stdlib);
    result.extend(third_party);
    result
}

impl OrderingDiscipline {
    fn check_derive_order(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        for item in &file.syntax.items {
            let attrs = match item {
                Item::Struct(s) => &s.attrs,
                Item::Enum(e) => &e.attrs,
                _ => continue,
            };

            for attr in attrs {
                if !attr.path().is_ident("derive") {
                    continue;
                }

                let mut trait_names: Vec<String> = Vec::new();
                let mut derive_span_start = None;

                if let syn::Meta::List(meta_list) = &attr.meta {
                    // Get byte range of the entire derive attribute
                    let tokens = &meta_list.tokens;
                    // We need the span of the full attribute for replacement
                    // Use proc_macro2 spans to get offsets
                    derive_span_start = Some(attr.pound_token.span.start());

                    // Parse trait names from tokens
                    for token in tokens.clone() {
                        if let proc_macro2::TokenTree::Ident(ident) = token {
                            trait_names.push(ident.to_string());
                        }
                    }
                }

                if trait_names.is_empty() {
                    continue;
                }

                let sorted = sorted_derive_list(&trait_names);
                if trait_names == sorted {
                    continue;
                }

                // Find the byte offsets of the derive attribute in source
                let attr_start_line = derive_span_start.map(|s| s.line).unwrap_or(1);
                let attr_start_col = derive_span_start.map(|s| s.column).unwrap_or(0);

                // Search for the derive attribute text in the source to get byte offsets
                let (byte_start, byte_end) =
                    find_derive_byte_range(&file.content, attr_start_line, attr_start_col);

                let (line, column) = file.line_map.offset_to_position(byte_start);
                let replacement = format!("#[derive({})]", sorted.join(", "));

                let mut message_parts = Vec::new();
                let has_copy = trait_names.contains(&"Copy".to_string());
                let copy_pos = trait_names.iter().position(|t| t == "Copy");
                if has_copy && copy_pos != Some(0) {
                    message_parts.push("Copy should be the first trait in derive".to_string());
                }

                // Check stdlib ordering
                let stdlib_in_order: Vec<&String> = trait_names
                    .iter()
                    .filter(|t| *t != "Copy" && is_stdlib_trait(t))
                    .collect();
                let mut stdlib_sorted = stdlib_in_order.clone();
                stdlib_sorted.sort();
                if stdlib_in_order != stdlib_sorted {
                    message_parts.push("stdlib traits should be in alphabetical order".to_string());
                }

                if message_parts.is_empty() {
                    // third-party not sorted
                    message_parts.push("third-party traits should be in alphabetical order".to_string());
                }

                violations.push(Violation {
                    discipline: "ordering",
                    rule: "derive_order",
                    message: message_parts.join("; "),
                    location: Location {
                        file: file.path.clone(),
                        line,
                        column,
                        length: Some(byte_end - byte_start),
                    },
                    suggestion: Some(replacement.clone()),
                    fix: Some(Fix {
                        description: "Reorder derive traits".to_string(),
                        edits: vec![TextEdit {
                            start: byte_start,
                            end: byte_end,
                            replacement,
                        }],
                    }),
                    auto_fixable: true,
                });
            }
        }

        violations
    }

    fn check_field_visibility_order(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        for item in &file.syntax.items {
            let item_struct = match item {
                Item::Struct(s) => s,
                _ => continue,
            };

            let fields = match &item_struct.fields {
                Fields::Named(named) => &named.named,
                _ => continue,
            };

            let mut seen_private = false;
            for field in fields {
                let is_pub = matches!(field.vis, Visibility::Public(_));
                if !is_pub {
                    seen_private = true;
                } else if seen_private {
                    // pub field after a private field
                    let span = field
                        .ident
                        .as_ref()
                        .map(|i| i.span())
                        .unwrap_or_else(|| field.vis.span());
                    let start = span.start();
                    let offset = line_col_to_byte_offset(&file.content, start.line, start.column);
                    let (line, column) = file.line_map.offset_to_position(offset);

                    violations.push(Violation {
                        discipline: "ordering",
                        rule: "field_visibility_order",
                        message: "Public fields should come before private fields".to_string(),
                        location: Location {
                            file: file.path.clone(),
                            line,
                            column,
                            length: None,
                        },
                        suggestion: Some(
                            "Move public fields before private fields".to_string(),
                        ),
                        fix: None,
                        auto_fixable: false,
                    });
                    break; // one violation per struct
                }
            }
        }

        violations
    }

    fn check_definition_order(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();
        let mut seen_private = false;

        for item in &file.syntax.items {
            let (is_pub, span, kind) = match item {
                Item::Fn(f) => (
                    matches!(f.vis, Visibility::Public(_)),
                    f.sig.ident.span(),
                    "function",
                ),
                Item::Struct(s) => (
                    matches!(s.vis, Visibility::Public(_)),
                    s.ident.span(),
                    "struct",
                ),
                _ => continue,
            };

            if !is_pub {
                seen_private = true;
            } else if seen_private {
                let start = span.start();
                let offset = line_col_to_byte_offset(&file.content, start.line, start.column);
                let (line, column) = file.line_map.offset_to_position(offset);

                violations.push(Violation {
                    discipline: "ordering",
                    rule: "definition_order",
                    message: format!(
                        "Public {} should appear before private items",
                        kind
                    ),
                    location: Location {
                        file: file.path.clone(),
                        line,
                        column,
                        length: None,
                    },
                    suggestion: Some(
                        "Move public items before private items".to_string(),
                    ),
                    fix: None,
                    auto_fixable: false,
                });
            }
        }

        violations
    }

    /// Check that within blocks, declarations follow the order: const, static, let, let mut.
    fn check_declaration_order(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut visitor = DeclOrderVisitor {
            file,
            violations: Vec::new(),
        };
        syn::visit::visit_file(&mut visitor, &file.syntax);
        visitor.violations
    }

    /// Check that impl blocks for a given type follow the specified ordering:
    /// inherent -> unsafe std trait -> unsafe local trait -> unsafe 3rd party trait
    /// -> std trait -> local trait -> 3rd party trait
    fn check_impl_block_order(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        // Group impl blocks by their target type name
        let mut impl_blocks: Vec<(String, usize, proc_macro2::Span)> = Vec::new();

        for item in &file.syntax.items {
            if let Item::Impl(item_impl) = item {
                let type_name = type_name_from_impl(item_impl);
                let priority = impl_block_priority(item_impl);
                impl_blocks.push((type_name, priority, item_impl.impl_token.span));
            }
        }

        // Check ordering within each type
        let mut by_type: std::collections::HashMap<String, Vec<(usize, proc_macro2::Span)>> =
            std::collections::HashMap::new();
        for (type_name, priority, span) in impl_blocks {
            by_type.entry(type_name).or_default().push((priority, span));
        }

        for (_type_name, blocks) in &by_type {
            let mut max_priority = 0;
            for &(priority, span) in blocks {
                if priority < max_priority {
                    let start = span.start();
                    let offset =
                        line_col_to_byte_offset(&file.content, start.line, start.column);
                    let (line, column) = file.line_map.offset_to_position(offset);
                    violations.push(Violation {
                        discipline: "ordering",
                        rule: "impl_block_order",
                        message: "impl blocks should be ordered: inherent, then unsafe trait impls, then safe trait impls".to_string(),
                        location: Location {
                            file: file.path.clone(),
                            line,
                            column,
                            length: None,
                        },
                        suggestion: Some(
                            "Reorder impl blocks: inherent first, then trait impls (unsafe before safe, std before local before third-party)".to_string(),
                        ),
                        fix: None,
                        auto_fixable: false,
                    });
                }
                if priority > max_priority {
                    max_priority = priority;
                }
            }
        }

        violations
    }
}

/// Find the byte range of a `#[derive(...)]` attribute starting at the given line/column.
fn find_derive_byte_range(content: &str, line: usize, column: usize) -> (usize, usize) {
    let start = line_col_to_byte_offset(content, line, column);
    // Find the closing `]` after the start
    let mut depth = 0;
    let mut end = start;
    for (idx, ch) in content[start..].char_indices() {
        match ch {
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    end = start + idx + 1;
                    break;
                }
            }
            _ => {}
        }
    }
    (start, end)
}

/// Classify a declaration statement for ordering purposes.
/// Returns: 0 = const, 1 = static, 2 = let/let mut (grouped together)
/// We only distinguish const/static vs let to avoid false positives
/// from data-dependent let/let mut orderings.
fn decl_priority(stmt: &syn::Stmt) -> Option<(usize, proc_macro2::Span)> {
    match stmt {
        syn::Stmt::Item(Item::Const(c)) => Some((0, c.ident.span())),
        syn::Stmt::Item(Item::Static(s)) => Some((1, s.ident.span())),
        syn::Stmt::Local(local) => {
            let span = local.let_token.span;
            Some((2, span))
        }
        _ => None,
    }
}

/// Visitor that checks declaration ordering within blocks.
struct DeclOrderVisitor<'a> {
    file: &'a ParsedFile,
    violations: Vec<Violation>,
}

impl<'ast, 'a> Visit<'ast> for DeclOrderVisitor<'a> {
    fn visit_block(&mut self, block: &'ast syn::Block) {
        // Check consecutive declarations within this block
        let mut max_priority: Option<usize> = None;

        for stmt in &block.stmts {
            if let Some((priority, span)) = decl_priority(stmt) {
                if let Some(max) = max_priority {
                    if priority < max {
                        let start = span.start();
                        let offset = line_col_to_byte_offset(
                            &self.file.content,
                            start.line,
                            start.column,
                        );
                        let (line, column) = self.file.line_map.offset_to_position(offset);
                        let kind = match priority {
                            0 => "const",
                            1 => "static",
                            2 => "let",
                            _ => "declaration",
                        };
                        let prev_kind = match max {
                            0 => "const",
                            1 => "static",
                            2 => "let",
                            _ => "declaration",
                        };
                        self.violations.push(Violation {
                            discipline: "ordering",
                            rule: "declaration_order",
                            message: format!(
                                "`{}` declaration should appear before `{}` declarations",
                                kind, prev_kind
                            ),
                            location: Location {
                                file: self.file.path.clone(),
                                line,
                                column,
                                length: None,
                            },
                            suggestion: Some(
                                "Order declarations: const, static, let, let mut".to_string(),
                            ),
                            fix: None,
                            auto_fixable: false,
                        });
                        // Only report first violation per block
                        break;
                    }
                    if priority > max {
                        max_priority = Some(priority);
                    }
                } else {
                    max_priority = Some(priority);
                }
            } else {
                // Non-declaration statement resets the sequence
                max_priority = None;
            }
        }

        // Continue visiting nested blocks
        syn::visit::visit_block(self, block);
    }
}

/// Extract a simple type name from an impl block's self_ty.
fn type_name_from_impl(item_impl: &syn::ItemImpl) -> String {
    match &*item_impl.self_ty {
        syn::Type::Path(type_path) => type_path
            .path
            .segments
            .last()
            .map(|seg| seg.ident.to_string())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

/// Well-known standard library traits for ordering classification.
const STD_TRAIT_NAMES: &[&str] = &[
    "Add", "AddAssign", "AsMut", "AsRef", "BitAnd", "BitOr", "BitXor", "Borrow",
    "BorrowMut", "Clone", "Debug", "Default", "Deref", "DerefMut", "Display", "Div",
    "Drop", "Eq", "Error", "From", "FromIterator", "FromStr", "Future", "Hash",
    "Index", "IndexMut", "Into", "IntoIterator", "Iterator", "Mul", "Neg", "Not",
    "Ord", "PartialEq", "PartialOrd", "Read", "Send", "Shl", "Shr", "Stream",
    "Sub", "Sync", "TryFrom", "TryInto", "Write",
];

/// Assign a priority to an impl block for ordering.
/// 0 = inherent, 1 = unsafe std trait, 2 = unsafe local trait, 3 = unsafe 3rd party,
/// 4 = std trait, 5 = local trait, 6 = 3rd party trait
fn impl_block_priority(item_impl: &syn::ItemImpl) -> usize {
    let is_unsafe = item_impl.unsafety.is_some();

    match &item_impl.trait_ {
        None => 0, // inherent impl
        Some((_, path, _)) => {
            let trait_name = path
                .segments
                .last()
                .map(|s| s.ident.to_string())
                .unwrap_or_default();
            let is_std = STD_TRAIT_NAMES.contains(&trait_name.as_str());
            match (is_unsafe, is_std) {
                (true, true) => 1,
                (true, false) => 2, // could be local or 3rd party, treat as same
                (false, true) => 4,
                (false, false) => 5,
            }
        }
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
    fn test_derive_order_copy_first() {
        let source = r#"
#[derive(Copy, Clone, Debug)]
struct Point {
    x: i32,
    y: i32,
}
"#;

        let file = parse_source(source);
        let discipline = OrderingDiscipline::default();
        let violations = discipline.check(&file);

        // Copy first, then others should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_public_fields_first() {
        let source = r#"
struct Config {
    pub host: String,
    pub port: u16,
    timeout: u64,
}
"#;

        let file = parse_source(source);
        let discipline = OrderingDiscipline::default();
        let violations = discipline.check(&file);

        // Public fields before private should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_public_before_private_items() {
        let source = r#"
pub fn public_fn() {}
fn private_fn() {}
"#;

        let file = parse_source(source);
        let discipline = OrderingDiscipline::default();
        let violations = discipline.check(&file);

        // Public items before private should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_impl_after_type() {
        let source = r#"
struct MyType;

impl MyType {
    fn new() -> Self {
        Self
    }
}
"#;

        let file = parse_source(source);
        let discipline = OrderingDiscipline::default();
        let violations = discipline.check(&file);

        // Impl after type definition should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_declaration_order() {
        let source = r#"
fn process() {
    const MAX: i32 = 100;
    static GLOBAL: i32 = 42;
    let value = 10;
    let mut counter = 0;
}
"#;

        let file = parse_source(source);
        let discipline = OrderingDiscipline::default();
        let violations = discipline.check(&file);

        // const -> static -> let -> let mut should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_derive_order_copy_not_first_violation() {
        let source = r#"
#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
    y: i32,
}
"#;

        let file = parse_source(source);
        let discipline = OrderingDiscipline::default();
        let violations = discipline.check(&file);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule, "derive_order");
        assert!(violations[0].message.contains("Copy"));
    }

    #[test]
    fn test_derive_order_fix() {
        let source = r#"
#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
    y: i32,
}
"#;

        let file = parse_source(source);
        let discipline = OrderingDiscipline::default();
        let violations = discipline.check(&file);

        assert_eq!(violations.len(), 1);
        assert!(violations[0].auto_fixable);
        let fix = violations[0].fix.as_ref().expect("should have a fix");
        assert_eq!(fix.edits.len(), 1);
        assert_eq!(fix.edits[0].replacement, "#[derive(Copy, Clone, Debug)]");
    }

    #[test]
    fn test_private_field_before_public_violation() {
        let source = r#"
struct Config {
    timeout: u64,
    pub host: String,
}
"#;

        let file = parse_source(source);
        let discipline = OrderingDiscipline::default();
        let violations = discipline.check(&file);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule, "field_visibility_order");
        assert!(violations[0].message.contains("Public fields"));
    }

    #[test]
    fn test_private_fn_before_public_violation() {
        let source = r#"
fn private_fn() {}
pub fn public_fn() {}
"#;

        let file = parse_source(source);
        let discipline = OrderingDiscipline::default();
        let violations = discipline.check(&file);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule, "definition_order");
        assert!(violations[0].message.contains("Public"));
    }

    #[test]
    fn test_declaration_order_violation() {
        let source = r#"
fn process() {
    let value = 10;
    const MAX: i32 = 100;
}
"#;

        let file = parse_source(source);
        let discipline = OrderingDiscipline::default();
        let violations = discipline.check(&file);

        let decl_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "declaration_order")
            .collect();
        assert_eq!(decl_violations.len(), 1);
    }

    #[test]
    fn test_declaration_order_pass() {
        let source = r#"
fn process() {
    const MAX: i32 = 100;
    let value = 10;
}
"#;

        let file = parse_source(source);
        let discipline = OrderingDiscipline::default();
        let violations = discipline.check(&file);

        let decl_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "declaration_order")
            .collect();
        assert_eq!(decl_violations.len(), 0);
    }

    #[test]
    fn test_impl_block_order_violation() {
        let source = r#"
struct MyType;

trait MyTrait {
    fn do_thing(&self);
}

impl std::fmt::Display for MyType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "MyType")
    }
}

impl MyType {
    fn new() -> Self { Self }
}
"#;

        let file = parse_source(source);
        let discipline = OrderingDiscipline::default();
        let violations = discipline.check(&file);

        let impl_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "impl_block_order")
            .collect();
        // inherent impl (priority 0) after trait impl (priority 4) should be flagged
        assert_eq!(impl_violations.len(), 1);
    }

    #[test]
    fn test_impl_block_order_pass() {
        let source = r#"
struct MyType;

impl MyType {
    fn new() -> Self { Self }
}

impl std::fmt::Display for MyType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "MyType")
    }
}
"#;

        let file = parse_source(source);
        let discipline = OrderingDiscipline::default();
        let violations = discipline.check(&file);

        let impl_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "impl_block_order")
            .collect();
        assert_eq!(impl_violations.len(), 0);
    }
}
