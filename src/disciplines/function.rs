//! Discipline 7: Function Discipline
//!
//! This module implements checks for function best practices:
//! - Single-use generic type parameters (suggest `impl Trait`)
//! - Unused parameters

use crate::{Discipline, Location, ParsedFile, Violation};
use syn::visit::Visit;
use syn::{GenericParam, ItemFn, Pat};

pub struct FunctionDiscipline;

impl Default for FunctionDiscipline {
    fn default() -> Self {
        Self
    }
}

impl Discipline for FunctionDiscipline {
    fn id(&self) -> &'static str {
        "function"
    }

    fn check(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut visitor = FunctionVisitor {
            file,
            violations: Vec::new(),
        };
        syn::visit::visit_file(&mut visitor, &file.syntax);
        visitor.violations
    }

}

struct FunctionVisitor<'a> {
    file: &'a ParsedFile,
    violations: Vec<Violation>,
}

impl<'a> FunctionVisitor<'a> {
    fn check_single_use_generics(&mut self, item_fn: &ItemFn) {
        // Collect type parameter names
        let type_params: Vec<String> = item_fn
            .sig
            .generics
            .params
            .iter()
            .filter_map(|p| match p {
                GenericParam::Type(tp) => Some(tp.ident.to_string()),
                _ => None,
            })
            .collect();

        if type_params.is_empty() {
            return;
        }

        // Convert the signature (params + return type) to string for counting
        let sig = &item_fn.sig;

        for param_name in &type_params {
            // Count occurrences of the type param name in the signature string
            // We need to be careful to match whole identifiers, but for simplicity
            // we count substring occurrences excluding the generic declaration itself.
            // Build signature string without the generics declaration part.
            let mut params_and_ret = String::new();
            for input in &sig.inputs {
                params_and_ret.push_str(&quote::quote!(#input).to_string());
                params_and_ret.push(' ');
            }
            if let syn::ReturnType::Type(_, ty) = &sig.output {
                params_and_ret.push_str(&quote::quote!(#ty).to_string());
            }

            let count = count_ident_occurrences(&params_and_ret, param_name);

            if count <= 1 {
                let start = item_fn.sig.ident.span().start();

                self.violations.push(Violation {
                    discipline: "function",
                    rule: "single_use_generic",
                    message: format!(
                        "Generic type parameter `{}` is used only once in function `{}`; consider using `impl Trait` instead",
                        param_name,
                        item_fn.sig.ident
                    ),
                    location: Location {
                        file: self.file.path.clone(),
                        line: start.line,
                        column: start.column + 1,
                        length: None,
                    },
                    suggestion: Some(format!(
                        "Replace `{}` with `impl Trait` syntax",
                        param_name
                    )),
                    fix: None,
                    auto_fixable: false,
                });
            }
        }
    }

    fn check_unused_params(&mut self, item_fn: &ItemFn) {
        let block = &item_fn.block;
        let body_string = quote::quote!(#block).to_string();

        for input in &item_fn.sig.inputs {
            if let syn::FnArg::Typed(pat_type) = input {
                if let Pat::Ident(pat_ident) = pat_type.pat.as_ref() {
                    let name = pat_ident.ident.to_string();
                    if name.starts_with('_') {
                        continue;
                    }
                    if count_ident_occurrences(&body_string, &name) == 0 {
                        let start = pat_ident.ident.span().start();
                        let line = start.line;
                        let column = start.column + 1;

                        self.violations.push(Violation {
                            discipline: "function",
                            rule: "unused_param",
                            message: format!(
                                "Parameter `{}` in function `{}` appears unused",
                                name, item_fn.sig.ident
                            ),
                            location: Location {
                                file: self.file.path.clone(),
                                line,
                                column,
                                length: None,
                            },
                            suggestion: Some(format!(
                                "Add `let _ = {};` at the start of the function body, or prefix with `_`",
                                name
                            )),
                            fix: None,
                            auto_fixable: false,
                        });
                    }
                }
            }
        }
    }

    /// Check that functions returning `Result<()>` don't tail-return another
    /// function call directly. They should use `?` and explicit `Ok(())`.
    fn check_no_information_return(&mut self, item_fn: &ItemFn) {
        // Check if return type is Result<()>
        let ret_str = match &item_fn.sig.output {
            syn::ReturnType::Type(_, ty) => quote::quote!(#ty).to_string(),
            _ => return,
        };

        // Conservative: match Result<()> with any error type
        let normalized = ret_str.replace(' ', "");
        if !normalized.starts_with("Result<()") {
            return;
        }

        // Check the last statement in the block
        let stmts = &item_fn.block.stmts;
        if stmts.is_empty() {
            return;
        }

        let last = &stmts[stmts.len() - 1];
        // The last statement should be an expression (no semicolon) that is a function/method call
        if let syn::Stmt::Expr(expr, None) = last {
            // It's a tail expression without semicolon
            // Check it's not Ok(...) and not a ? expression
            let expr_str = quote::quote!(#expr).to_string();
            if expr_str.starts_with("Ok") {
                return;
            }
            // Check if it looks like a function/method call
            match expr {
                syn::Expr::Call(_) | syn::Expr::MethodCall(_) => {
                    let start = item_fn.sig.ident.span().start();
                    self.violations.push(Violation {
                        discipline: "function",
                        rule: "no_information_return",
                        message: format!(
                            "function `{}` returns `Result<()>` but tail-returns a call; use `?` and explicit `Ok(())`",
                            item_fn.sig.ident
                        ),
                        location: Location {
                            file: self.file.path.clone(),
                            line: start.line,
                            column: start.column + 1,
                            length: None,
                        },
                        suggestion: Some(
                            "Replace the tail call with `call()?; Ok(())`".to_string(),
                        ),
                        fix: None,
                        auto_fixable: false,
                    });
                }
                _ => {}
            }
        }
    }
}

/// Count occurrences of `ident` as a whole word in `text`.
/// A whole word is bounded by non-alphanumeric/underscore characters.
fn count_ident_occurrences(text: &str, ident: &str) -> usize {
    let mut count = 0;
    let bytes = text.as_bytes();
    let ident_bytes = ident.as_bytes();
    let ident_len = ident_bytes.len();

    let mut i = 0;
    while i + ident_len <= bytes.len() {
        if &bytes[i..i + ident_len] == ident_bytes {
            let before_ok = i == 0 || !is_ident_char(bytes[i - 1]);
            let after_ok =
                i + ident_len == bytes.len() || !is_ident_char(bytes[i + ident_len]);
            if before_ok && after_ok {
                count += 1;
            }
            i += ident_len;
        } else {
            i += 1;
        }
    }
    count
}

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

impl<'ast, 'a> Visit<'ast> for FunctionVisitor<'a> {
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        self.check_single_use_generics(node);
        self.check_unused_params(node);
        self.check_no_information_return(node);
        syn::visit::visit_item_fn(self, node);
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
    fn test_unit_return_with_semicolon() {
        let source = r#"
fn process() {
    println!("done");
}
"#;

        let file = parse_source(source);
        let discipline = FunctionDiscipline::default();
        let violations = discipline.check(&file);

        // Unit return with semicolon should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_result_unit_explicit_ok() {
        let source = r#"
fn process() -> Result<(), Error> {
    do_something()?;
    Ok(())
}
"#;

        let file = parse_source(source);
        let discipline = FunctionDiscipline::default();
        let violations = discipline.check(&file);

        // Explicit Ok(()) should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_impl_trait_hiding() {
        let source = r#"
fn process(items: impl Iterator<Item = i32>) -> i32 {
    items.sum()
}
"#;

        let file = parse_source(source);
        let discipline = FunctionDiscipline::default();
        let violations = discipline.check(&file);

        // Using impl Trait should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_lifetime_elision() {
        let source = r#"
fn first(items: &[i32]) -> &i32 {
    &items[0]
}
"#;

        let file = parse_source(source);
        let discipline = FunctionDiscipline::default();
        let violations = discipline.check(&file);

        // Elided lifetimes should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_unused_param_explicit() {
        let source = r#"
fn process(_unused: i32, value: i32) -> i32 {
    value
}
"#;

        let file = parse_source(source);
        let discipline = FunctionDiscipline::default();
        let violations = discipline.check(&file);

        // _ prefix for unused params should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_single_use_generic_violation() {
        let source = r#"
fn process<T: Display>(value: T) -> String {
    value.to_string()
}
"#;

        let file = parse_source(source);
        let discipline = FunctionDiscipline::default();
        let violations = discipline.check(&file);

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule, "single_use_generic");
        assert!(violations[0].message.contains("T"));
    }

    #[test]
    fn test_multi_use_generic_pass() {
        let source = r#"
fn swap<T>(a: T, b: T) -> (T, T) {
    (b, a)
}
"#;

        let file = parse_source(source);
        let discipline = FunctionDiscipline::default();
        let violations = discipline.check(&file);

        // T is used multiple times, should pass
        let generic_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "single_use_generic")
            .collect();
        assert_eq!(generic_violations.len(), 0);
    }

    #[test]
    fn test_no_information_return_violation() {
        let source = r#"
type Error = ();
type Result<T> = std::result::Result<T, Error>;
fn do_something() -> Result<()> { Ok(()) }

fn setup() -> Result<()> {
    do_something()
}
"#;

        let file = parse_source(source);
        let discipline = FunctionDiscipline::default();
        let violations = discipline.check(&file);

        let ret_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "no_information_return")
            .collect();
        assert_eq!(ret_violations.len(), 1);
    }

    #[test]
    fn test_no_information_return_pass() {
        let source = r#"
type Error = ();
type Result<T> = std::result::Result<T, Error>;
fn do_something() -> Result<()> { Ok(()) }

fn setup() -> Result<()> {
    do_something()?;
    Ok(())
}
"#;

        let file = parse_source(source);
        let discipline = FunctionDiscipline::default();
        let violations = discipline.check(&file);

        let ret_violations: Vec<_> = violations
            .iter()
            .filter(|v| v.rule == "no_information_return")
            .collect();
        assert_eq!(ret_violations.len(), 0);
    }
}
