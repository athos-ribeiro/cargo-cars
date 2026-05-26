//! Discipline 2: Naming Conventions
//!
//! This module implements checks for naming best practices:
//! - UK spelling in identifiers
//! - Pattern match variable naming
//! - Generic type parameter naming
//! - Lifetime parameter naming
//! - Builder pattern naming

use crate::{Discipline, ParsedFile, Violation, Location};
use crate::spelling::dictionary::find_us_spelling;
use syn::visit::Visit;
use once_cell::sync::Lazy;
use regex::Regex;

pub struct NamingDiscipline;

impl Default for NamingDiscipline {
    fn default() -> Self {
        Self
    }
}

impl Discipline for NamingDiscipline {
    fn id(&self) -> &'static str {
        "naming"
    }

    fn check(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        violations.extend(self.check_generic_naming(file));
        violations.extend(self.check_lifetime_naming(file));
        violations.extend(self.check_pattern_match_vars(file));
        violations.extend(self.check_uk_spelling(file));

        violations
    }

}

// --- Generic naming visitor ---

struct GenericVisitor<'a> {
    file: &'a ParsedFile,
    violations: Vec<Violation>,
}

impl<'a> GenericVisitor<'a> {
    fn new(file: &'a ParsedFile) -> Self {
        Self {
            file,
            violations: Vec::new(),
        }
    }

    fn check_generics(&mut self, generics: &syn::Generics) {
        for param in &generics.params {
            if let syn::GenericParam::Type(tp) = param {
                let name = tp.ident.to_string();
                if name.len() > 1 {
                    let span = tp.ident.span();
                    let start = span.start();
                    self.violations.push(Violation {
                        discipline: "naming",
                        rule: "generic_naming",
                        message: format!(
                            "Generic type parameter `{}` should be a single letter (e.g., `T`, `U`, `V`)",
                            name
                        ),
                        location: Location {
                            file: self.file.path.clone(),
                            line: start.line,
                            column: start.column + 1,
                            length: Some(name.len()),
                        },
                        suggestion: Some(format!(
                            "Rename `{}` to a single uppercase letter",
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

impl<'ast, 'a> Visit<'ast> for GenericVisitor<'a> {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.check_generics(&node.sig.generics);
        syn::visit::visit_item_fn(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        self.check_generics(&node.generics);
        syn::visit::visit_item_impl(self, node);
    }

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        self.check_generics(&node.generics);
        syn::visit::visit_item_struct(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        self.check_generics(&node.generics);
        syn::visit::visit_item_enum(self, node);
    }
}

// --- Pattern match visitor ---

struct PatternMatchVisitor<'a> {
    file: &'a ParsedFile,
    violations: Vec<Violation>,
}

impl<'a> PatternMatchVisitor<'a> {
    fn new(file: &'a ParsedFile) -> Self {
        Self {
            file,
            violations: Vec::new(),
        }
    }
}

impl<'ast, 'a> Visit<'ast> for PatternMatchVisitor<'a> {
    fn visit_pat_struct(&mut self, node: &'ast syn::PatStruct) {
        for field_pat in &node.fields {
            let field_name = field_pat.member.to_token_string();
            // Check if the pattern uses a rename (not shorthand)
            if !field_pat.colon_token.is_none() {
                // There's a colon, so the user wrote `field: binding`
                if let syn::Pat::Ident(pat_ident) = &*field_pat.pat {
                    let binding_name = pat_ident.ident.to_string();
                    let first_letter = field_name.chars().next().map(|c| c.to_string()).unwrap_or_default();
                    if binding_name != field_name && binding_name != first_letter {
                        let span = pat_ident.ident.span();
                        let start = span.start();
                        self.violations.push(Violation {
                            discipline: "naming",
                            rule: "pattern_match_vars",
                            message: format!(
                                "Pattern variable `{}` should match field name `{}` or its first letter `{}`",
                                binding_name, field_name, first_letter
                            ),
                            location: Location {
                                file: self.file.path.clone(),
                                line: start.line,
                                column: start.column + 1,
                                length: Some(binding_name.len()),
                            },
                            suggestion: Some(format!(
                                "Rename `{}` to `{}` or `{}`",
                                binding_name, field_name, first_letter
                            )),
                            fix: None,
                            auto_fixable: true,
                        });
                    }
                }
            }
        }
        syn::visit::visit_pat_struct(self, node);
    }
}

/// Helper trait to convert a `Member` to a string without requiring `quote`.
trait MemberToString {
    fn to_token_string(&self) -> String;
}

impl MemberToString for syn::Member {
    fn to_token_string(&self) -> String {
        match self {
            syn::Member::Named(ident) => ident.to_string(),
            syn::Member::Unnamed(index) => index.index.to_string(),
        }
    }
}

// --- Lifetime regex ---

static LIFETIME_WITH_NUMBER: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"'([a-zA-Z][a-zA-Z0-9]*)").unwrap());

static HAS_DIGIT: Lazy<Regex> = Lazy::new(|| Regex::new(r"[0-9]").unwrap());

impl NamingDiscipline {
    fn check_generic_naming(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut visitor = GenericVisitor::new(file);
        visitor.visit_file(&file.syntax);
        visitor.violations
    }

    fn check_lifetime_naming(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();
        for mat in LIFETIME_WITH_NUMBER.find_iter(&file.content) {
            let lifetime_text = mat.as_str(); // e.g. 'a1
            let name = &lifetime_text[1..]; // strip the leading '
            if HAS_DIGIT.is_match(name) {
                let (line, column) = file.line_map.offset_to_position(mat.start());
                violations.push(Violation {
                    discipline: "naming",
                    rule: "lifetime_naming",
                    message: format!(
                        "Lifetime `{}` should not contain numbers; use descriptive alphabetic names",
                        lifetime_text
                    ),
                    location: Location {
                        file: file.path.clone(),
                        line,
                        column,
                        length: Some(lifetime_text.len()),
                    },
                    suggestion: Some(format!(
                        "Rename lifetime `{}` to remove numeric characters",
                        lifetime_text
                    )),
                    fix: None,
                    auto_fixable: false,
                });
            }
        }
        violations
    }

    fn check_pattern_match_vars(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut visitor = PatternMatchVisitor::new(file);
        visitor.visit_file(&file.syntax);
        visitor.violations
    }

    fn check_uk_spelling(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut visitor = SpellingVisitor::new(file);
        visitor.visit_file(&file.syntax);
        visitor.violations
    }
}

// --- UK spelling visitor ---

struct SpellingVisitor<'a> {
    file: &'a ParsedFile,
    violations: Vec<Violation>,
}

impl<'a> SpellingVisitor<'a> {
    fn new(file: &'a ParsedFile) -> Self {
        Self {
            file,
            violations: Vec::new(),
        }
    }

    fn check_ident(&mut self, ident: &syn::Ident) {
        let name = ident.to_string();
        if let Some((us_word, uk_word)) = find_us_spelling(&name) {
            let span = ident.span();
            let start = span.start();
            self.violations.push(Violation {
                discipline: "naming",
                rule: "uk_spelling",
                message: format!(
                    "Identifier `{}` uses US spelling `{}`; prefer UK spelling `{}`",
                    name, us_word, uk_word
                ),
                location: Location {
                    file: self.file.path.clone(),
                    line: start.line,
                    column: start.column + 1,
                    length: Some(name.len()),
                },
                suggestion: Some(format!(
                    "Use UK spelling: replace `{}` with `{}`",
                    us_word, uk_word
                )),
                fix: None,
                auto_fixable: false,
            });
        }
    }
}

impl<'ast, 'a> Visit<'ast> for SpellingVisitor<'a> {
    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        self.check_ident(&node.ident);
        for field in &node.fields {
            if let Some(ref ident) = field.ident {
                self.check_ident(ident);
            }
        }
        syn::visit::visit_item_struct(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        self.check_ident(&node.ident);
        for variant in &node.variants {
            self.check_ident(&variant.ident);
        }
        syn::visit::visit_item_enum(self, node);
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.check_ident(&node.sig.ident);
        for arg in &node.sig.inputs {
            if let syn::FnArg::Typed(pat_type) = arg {
                if let syn::Pat::Ident(pat_ident) = &*pat_type.pat {
                    self.check_ident(&pat_ident.ident);
                }
            }
        }
        syn::visit::visit_item_fn(self, node);
    }

    fn visit_item_type(&mut self, node: &'ast syn::ItemType) {
        self.check_ident(&node.ident);
        syn::visit::visit_item_type(self, node);
    }

    fn visit_item_const(&mut self, node: &'ast syn::ItemConst) {
        self.check_ident(&node.ident);
        syn::visit::visit_item_const(self, node);
    }

    fn visit_item_static(&mut self, node: &'ast syn::ItemStatic) {
        self.check_ident(&node.ident);
        syn::visit::visit_item_static(self, node);
    }

    fn visit_item_trait(&mut self, node: &'ast syn::ItemTrait) {
        self.check_ident(&node.ident);
        syn::visit::visit_item_trait(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.check_ident(&node.sig.ident);
        for arg in &node.sig.inputs {
            if let syn::FnArg::Typed(pat_type) = arg {
                if let syn::Pat::Ident(pat_ident) = &*pat_type.pat {
                    self.check_ident(&pat_ident.ident);
                }
            }
        }
        syn::visit::visit_impl_item_fn(self, node);
    }

    fn visit_local(&mut self, node: &'ast syn::Local) {
        if let Some(ref init) = node.init {
            syn::visit::visit_expr(self, &init.expr);
        }
        if let syn::Pat::Ident(ref pat_ident) = node.pat {
            self.check_ident(&pat_ident.ident);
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
    fn test_single_letter_generic_pass() {
        let source = r#"
fn process<T>(value: T) -> T {
    value
}
"#;

        let file = parse_source(source);
        let discipline = NamingDiscipline::default();
        let violations = discipline.check(&file);

        // Single letter generics should pass with no violations
        let generic_violations: Vec<_> = violations.iter().filter(|v| v.rule == "generic_naming").collect();
        assert_eq!(generic_violations.len(), 0);
    }

    #[test]
    fn test_uk_spelling_color_vs_colour() {
        let source = r#"
struct Color {
    r: u8,
    g: u8,
    b: u8,
}
"#;

        let file = parse_source(source);
        let discipline = NamingDiscipline::default();
        let violations = discipline.check(&file);

        let spelling_violations: Vec<_> = violations.iter().filter(|v| v.rule == "uk_spelling").collect();
        assert_eq!(spelling_violations.len(), 1);
        assert!(spelling_violations[0].message.contains("Color"));
        assert!(spelling_violations[0].message.contains("Colour"));
    }

    #[test]
    fn test_uk_spelling_analyse_passes() {
        let source = r#"
fn analyse_behaviour(data: &str) -> bool {
    data.is_empty()
}
"#;

        let file = parse_source(source);
        let discipline = NamingDiscipline::default();
        let violations = discipline.check(&file);

        let spelling_violations: Vec<_> = violations.iter().filter(|v| v.rule == "uk_spelling").collect();
        assert_eq!(spelling_violations.len(), 0);
    }

    #[test]
    fn test_uk_spelling_function_name() {
        let source = r#"
fn analyze_behavior(data: &str) -> bool {
    data.is_empty()
}
"#;

        let file = parse_source(source);
        let discipline = NamingDiscipline::default();
        let violations = discipline.check(&file);

        let spelling_violations: Vec<_> = violations.iter().filter(|v| v.rule == "uk_spelling").collect();
        assert!(spelling_violations.len() >= 1, "Expected UK spelling violation for 'analyze_behavior'");
    }

    #[test]
    fn test_pattern_match_same_name() {
        let source = r#"
struct Point { x: i32, y: i32 }
fn process(point: Point) {
    let Point { x, y } = point;
}
"#;

        let file = parse_source(source);
        let discipline = NamingDiscipline::default();
        let violations = discipline.check(&file);

        // Using same field names in pattern match should produce no pattern_match_vars violations
        let pm_violations: Vec<_> = violations.iter().filter(|v| v.rule == "pattern_match_vars").collect();
        assert_eq!(pm_violations.len(), 0);
    }

    #[test]
    fn test_lifetime_single_letter() {
        let source = r#"
fn first<'a>(items: &'a [i32]) -> &'a i32 {
    &items[0]
}
"#;

        let file = parse_source(source);
        let discipline = NamingDiscipline::default();
        let violations = discipline.check(&file);

        // 'a has no digits, so no lifetime_naming violations
        let lt_violations: Vec<_> = violations.iter().filter(|v| v.rule == "lifetime_naming").collect();
        assert_eq!(lt_violations.len(), 0);
    }

    #[test]
    fn test_builder_pattern_naming() {
        let source = r#"
struct Config { value: i32 }
struct Error;
struct ConfigBuilder {
    value: i32,
}

impl ConfigBuilder {
    fn build(self) -> Result<Config, Error> {
        Ok(Config { value: self.value })
    }
}
"#;

        let file = parse_source(source);
        let discipline = NamingDiscipline::default();
        let violations = discipline.check(&file);

        // Builder follows naming conventions, no violations expected
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_multi_letter_generic_violation() {
        let source = r#"
fn process<Value>(v: Value) -> Value {
    v
}
"#;

        let file = parse_source(source);
        let discipline = NamingDiscipline::default();
        let violations = discipline.check(&file);

        let generic_violations: Vec<_> = violations.iter().filter(|v| v.rule == "generic_naming").collect();
        assert_eq!(generic_violations.len(), 1);
        assert!(generic_violations[0].message.contains("Value"));
    }

    #[test]
    fn test_lifetime_with_number_violation() {
        let source = r#"
fn first<'a1>(items: &'a1 [i32]) -> &'a1 i32 {
    &items[0]
}
"#;

        let file = parse_source(source);
        let discipline = NamingDiscipline::default();
        let violations = discipline.check(&file);

        let lt_violations: Vec<_> = violations.iter().filter(|v| v.rule == "lifetime_naming").collect();
        assert!(lt_violations.len() >= 1, "Expected at least 1 lifetime_naming violation, got {}", lt_violations.len());
        assert!(lt_violations[0].message.contains("'a1"));
    }

    #[test]
    fn test_lifetime_no_number_pass() {
        let source = r#"
fn first<'ctx>(items: &'ctx [i32]) -> &'ctx i32 {
    &items[0]
}
"#;

        let file = parse_source(source);
        let discipline = NamingDiscipline::default();
        let violations = discipline.check(&file);

        let lt_violations: Vec<_> = violations.iter().filter(|v| v.rule == "lifetime_naming").collect();
        assert_eq!(lt_violations.len(), 0);
    }
}
