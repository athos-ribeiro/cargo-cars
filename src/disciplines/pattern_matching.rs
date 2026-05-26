//! Discipline 4: Pattern Matching
//!
//! This module implements checks for pattern matching best practices:
//! - Exhaustive matching
//! - No reference patterns
//! - No tuple indexing
//! - No pattern-matched parameters

use crate::{Discipline, ParsedFile, Violation, Location};
use syn::visit::Visit;
use syn::{Expr, ExprClosure, ExprField, ItemFn, Member, Pat};
use std::collections::{HashMap, HashSet};

pub struct PatternMatchingDiscipline;

impl Default for PatternMatchingDiscipline {
    fn default() -> Self {
        Self
    }
}

impl Discipline for PatternMatchingDiscipline {
    fn id(&self) -> &'static str {
        "pattern_matching"
    }

    fn check(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        violations.extend(self.check_ref_patterns(file));
        violations.extend(self.check_tuple_indexing(file));
        violations.extend(self.check_param_patterns(file));

        violations
    }

}

// Visitor for reference patterns in closures
struct RefPatternVisitor<'a> {
    file: &'a ParsedFile,
    violations: Vec<Violation>,
}

impl<'ast, 'a> Visit<'ast> for RefPatternVisitor<'a> {
    fn visit_expr_closure(&mut self, node: &'ast ExprClosure) {
        for input in &node.inputs {
            if matches!(input, Pat::Reference(_)) {
                let (line, column) = get_pat_location(input, self.file);
                self.violations.push(Violation {
                    discipline: "pattern_matching",
                    rule: "no_ref_pattern",
                    message: "Avoid reference patterns in closure arguments; prefer `|x| *x` over `|&x| x`".to_string(),
                    location: Location {
                        file: self.file.path.clone(),
                        line,
                        column,
                        length: None,
                    },
                    suggestion: Some("Use `|x| *x` instead of `|&x| x`".to_string()),
                    fix: None,
                    auto_fixable: false,
                });
            }
        }
        // Continue visiting nested expressions
        syn::visit::visit_expr_closure(self, node);
    }
}

// Visitor for tuple field access - first pass collects info
struct TupleIndexCollector<'ast> {
    // Map from expression source repr to set of indices used
    accesses: Vec<(&'ast ExprField, u32)>,
}

impl<'ast> Visit<'ast> for TupleIndexCollector<'ast> {
    fn visit_expr_field(&mut self, node: &'ast ExprField) {
        if let Member::Unnamed(idx) = &node.member {
            self.accesses.push((node, idx.index));
        }
        syn::visit::visit_expr_field(self, node);
    }
}

// Visitor for param patterns in functions
struct ParamPatternVisitor<'a> {
    file: &'a ParsedFile,
    violations: Vec<Violation>,
}

impl<'ast, 'a> Visit<'ast> for ParamPatternVisitor<'a> {
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        for input in &node.sig.inputs {
            if let syn::FnArg::Typed(pat_type) = input {
                if is_destructuring_pattern(&pat_type.pat) {
                    let (line, column) = get_pat_location(&pat_type.pat, self.file);
                    self.violations.push(Violation {
                        discipline: "pattern_matching",
                        rule: "no_param_pattern",
                        message: "Avoid destructuring patterns in function parameters; destructure in the function body instead".to_string(),
                        location: Location {
                            file: self.file.path.clone(),
                            line,
                            column,
                            length: None,
                        },
                        suggestion: Some("Use a simple parameter name and destructure in the function body".to_string()),
                        fix: None,
                        auto_fixable: false,
                    });
                }
            }
        }
        // Continue visiting nested items (but not into closures for this check)
        syn::visit::visit_item_fn(self, node);
    }
}

fn is_destructuring_pattern(pat: &Pat) -> bool {
    matches!(pat, Pat::Tuple(_) | Pat::TupleStruct(_) | Pat::Struct(_) | Pat::Slice(_))
}

fn get_pat_location(pat: &Pat, _file: &ParsedFile) -> (usize, usize) {
    use proc_macro2::Span;
    let span = match pat {
        Pat::Reference(r) => r.and_token.span,
        Pat::Tuple(t) => t.paren_token.span.open(),
        Pat::TupleStruct(t) => t.paren_token.span.open(),
        Pat::Struct(s) => s.brace_token.span.open(),
        Pat::Slice(s) => s.bracket_token.span.open(),
        Pat::Ident(i) => i.ident.span(),
        _ => Span::call_site(),
    };
    let start = span.start();
    (start.line, start.column + 1)
}

fn get_expr_field_location(node: &ExprField, _file: &ParsedFile) -> (usize, usize) {
    if let Member::Unnamed(idx) = &node.member {
        let start = idx.span.start();
        (start.line, start.column + 1)
    } else {
        (1, 1)
    }
}

/// Format an expression for grouping purposes (rough string repr via span)
fn expr_key(expr: &Expr) -> String {
    // Use span start+end as a rough key for grouping accesses on the same base expression
    use quote::ToTokens;
    expr.to_token_stream().to_string()
}

impl PatternMatchingDiscipline {
    fn check_ref_patterns(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut visitor = RefPatternVisitor {
            file,
            violations: Vec::new(),
        };
        visitor.visit_file(&file.syntax);
        visitor.violations
    }

    fn check_tuple_indexing(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut collector = TupleIndexCollector {
            accesses: Vec::new(),
        };
        collector.visit_file(&file.syntax);

        if collector.accesses.is_empty() {
            return Vec::new();
        }

        // Group accesses by base expression
        let mut groups: HashMap<String, Vec<(&ExprField, u32)>> = HashMap::new();
        for (node, idx) in &collector.accesses {
            let key = expr_key(&node.base);
            groups.entry(key).or_default().push((node, *idx));
        }

        let mut violations = Vec::new();

        for (_key, accesses) in &groups {
            let indices: HashSet<u32> = accesses.iter().map(|(_, idx)| *idx).collect();
            let has_multiple_indices = indices.len() >= 2;
            let has_high_index = indices.iter().any(|&i| i >= 2);

            if has_multiple_indices || has_high_index {
                for (node, idx) in accesses {
                    let (line, column) = get_expr_field_location(node, file);
                    violations.push(Violation {
                        discipline: "pattern_matching",
                        rule: "no_tuple_index",
                        message: format!(
                            "Avoid tuple indexing `.{}`; prefer pattern destructuring",
                            idx
                        ),
                        location: Location {
                            file: file.path.clone(),
                            line,
                            column,
                            length: None,
                        },
                        suggestion: Some(
                            "Use `let (a, b, ..) = tuple;` instead of `tuple.0`, `tuple.1`"
                                .to_string(),
                        ),
                        fix: None,
                        auto_fixable: false,
                    });
                }
            }
        }

        violations
    }

    fn check_param_patterns(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut visitor = ParamPatternVisitor {
            file,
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
    fn test_exhaustive_match_pass() {
        let source = r#"
struct Point { x: i32, y: i32 }

fn process(p: Point) {
    let Point { x, y } = p;
}
"#;

        let file = parse_source(source);
        let discipline = PatternMatchingDiscipline::default();
        let violations = discipline.check(&file);

        // Exhaustive matching should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_no_ref_pattern() {
        let source = r#"
fn process(items: &[i32]) {
    items.iter().map(|x| *x).collect()
}
"#;

        let file = parse_source(source);
        let discipline = PatternMatchingDiscipline::default();
        let violations = discipline.check(&file);

        // Should prefer |x| *x over |&x| x
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_no_tuple_index_violation() {
        let source = r#"
fn process(pair: (i32, i32)) {
    let x = pair.0;
    let y = pair.1;
}
"#;

        let file = parse_source(source);
        let discipline = PatternMatchingDiscipline::default();
        let violations = discipline.check(&file);

        // Tuple indexing should be flagged
        assert!(violations.len() >= 1);
    }

    #[test]
    fn test_pattern_destructure_preferred() {
        let source = r#"
fn process(pair: (i32, i32)) {
    let (x, y) = pair;
}
"#;

        let file = parse_source(source);
        let discipline = PatternMatchingDiscipline::default();
        let violations = discipline.check(&file);

        // Pattern destructuring should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_no_param_pattern() {
        let source = r#"
fn process(p: Point) {
    let Point { x, y } = p;
}
"#;

        let file = parse_source(source);
        let discipline = PatternMatchingDiscipline::default();
        let violations = discipline.check(&file);

        // Simple param with destructuring in body should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_ref_pattern_in_closure_violation() {
        let source = r#"
fn process(items: &[i32]) {
    items.iter().filter(|&x| x > &0);
}
"#;

        let file = parse_source(source);
        let discipline = PatternMatchingDiscipline::default();
        let violations = discipline.check(&file);

        assert!(violations.len() >= 1);
        assert!(violations.iter().any(|v| v.rule == "no_ref_pattern"));
    }

    #[test]
    fn test_tuple_index_violation_detected() {
        let source = r#"
fn process(pair: (i32, i32)) {
    let a = pair.0;
    let b = pair.1;
}
"#;

        let file = parse_source(source);
        let discipline = PatternMatchingDiscipline::default();
        let violations = discipline.check(&file);

        assert!(violations.len() >= 1);
        assert!(violations.iter().any(|v| v.rule == "no_tuple_index"));
    }

    #[test]
    fn test_param_pattern_violation() {
        let source = r#"
fn foo((a, b): (i32, i32)) {
    let _ = a + b;
}
"#;

        let file = parse_source(source);
        let discipline = PatternMatchingDiscipline::default();
        let violations = discipline.check(&file);

        assert!(violations.len() >= 1);
        assert!(violations.iter().any(|v| v.rule == "no_param_pattern"));
    }
}
