//! Discipline 11: Comment Discipline
//!
//! This module implements checks for comment best practices:
//! - First sentence of doc comments (max 2 lines)
//! - Article usage (definite vs indefinite)

use crate::{Discipline, Location, ParsedFile, Violation};
use syn::visit::Visit;

pub struct CommentDiscipline;

const MAX_FIRST_SENTENCE_LENGTH: usize = 120;

impl Default for CommentDiscipline {
    fn default() -> Self {
        Self
    }
}

impl Discipline for CommentDiscipline {
    fn id(&self) -> &'static str {
        "comment"
    }

    fn check(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        violations.extend(self.check_doc_comment_length(file));
        violations.extend(self.check_indefinite_articles(file));

        violations
    }

}

/// Extract doc comment text from a list of attributes.
/// Returns a vector of (line_number, text) pairs where line_number is the 1-based
/// line in the source where the doc attribute appears.
fn extract_doc_comments(attrs: &[syn::Attribute]) -> Vec<(usize, String)> {
    let mut docs = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("doc") {
            continue;
        }
        if let syn::Meta::NameValue(nv) = &attr.meta {
            if let syn::Expr::Lit(expr_lit) = &nv.value {
                if let syn::Lit::Str(lit_str) = &expr_lit.lit {
                    let line = attr.pound_token.span.start().line;
                    let text = lit_str.value();
                    docs.push((line, text));
                }
            }
        }
    }
    docs
}

/// Concatenate doc comment lines into a single string and return the line number
/// of the first doc attribute.
fn doc_comment_text(attrs: &[syn::Attribute]) -> Option<(usize, String)> {
    let docs = extract_doc_comments(attrs);
    if docs.is_empty() {
        return None;
    }
    let first_line = docs[0].0;
    let full_text: String = docs
        .iter()
        .map(|(_, t)| t.trim())
        .collect::<Vec<_>>()
        .join(" ");
    Some((first_line, full_text))
}

/// Extract the first sentence from doc text (up to the first `.`).
fn first_sentence(text: &str) -> &str {
    if let Some(dot_pos) = text.find('.') {
        &text[..dot_pos]
    } else {
        text
    }
}

impl CommentDiscipline {
    fn check_doc_comment_length(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut visitor = DocLengthVisitor {
            max_len: MAX_FIRST_SENTENCE_LENGTH,
            file,
            violations: Vec::new(),
        };
        visitor.visit_file(&file.syntax);
        visitor.violations
    }

    fn check_indefinite_articles(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut visitor = IndefiniteArticleVisitor {
            file,
            violations: Vec::new(),
        };
        visitor.visit_file(&file.syntax);
        visitor.violations
    }
}

struct DocLengthVisitor<'a> {
    max_len: usize,
    file: &'a ParsedFile,
    violations: Vec<Violation>,
}

impl<'a> DocLengthVisitor<'a> {
    fn check_attrs(&mut self, attrs: &[syn::Attribute]) {
        if let Some((line, text)) = doc_comment_text(attrs) {
            let sentence = first_sentence(&text);
            if sentence.len() > self.max_len {
                self.violations.push(Violation {
                    discipline: "comment",
                    rule: "doc_comment_length",
                    message: format!(
                        "First sentence of doc comment is {} characters (max {})",
                        sentence.len(),
                        self.max_len
                    ),
                    location: Location {
                        file: self.file.path.clone(),
                        line,
                        column: 1,
                        length: None,
                    },
                    suggestion: Some("Shorten the first sentence of the doc comment.".to_string()),
                    fix: None,
                    auto_fixable: false,
                });
            }
        }
    }
}

impl<'a, 'ast> Visit<'ast> for DocLengthVisitor<'a> {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_fn(self, node);
    }

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_struct(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_enum(self, node);
    }

    fn visit_item_trait(&mut self, node: &'ast syn::ItemTrait) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_trait(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_impl(self, node);
    }

    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_mod(self, node);
    }

    fn visit_item_const(&mut self, node: &'ast syn::ItemConst) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_const(self, node);
    }

    fn visit_item_static(&mut self, node: &'ast syn::ItemStatic) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_static(self, node);
    }

    fn visit_item_type(&mut self, node: &'ast syn::ItemType) {
        self.check_attrs(&node.attrs);
        syn::visit::visit_item_type(self, node);
    }
}

struct IndefiniteArticleVisitor<'a> {
    file: &'a ParsedFile,
    violations: Vec<Violation>,
}

/// Extract parameter names from a function signature.
fn extract_param_names(sig: &syn::Signature) -> Vec<String> {
    let mut names = Vec::new();
    for input in &sig.inputs {
        if let syn::FnArg::Typed(pat_type) = input {
            if let syn::Pat::Ident(pat_ident) = pat_type.pat.as_ref() {
                names.push(pat_ident.ident.to_string());
            }
        }
    }
    names
}

/// Words that commonly precede "a/an <param>" in doc comments when referring
/// to the parameter directly (as opposed to general English usage like "double a value").
const DOC_CONTEXT_WORDS: &[&str] = &[
    "takes", "accepts", "receives", "processes", "given", "with", "for",
    "returns", "and", "or", "then", "pass", "passes", "provides", "expects",
    "uses", "sets", "gets", "reads", "writes", "sends", "wraps",
];

/// Check if a match of "a/an <param>" at position `match_start` in `text_lower`
/// is likely referring to the function parameter (rather than general English).
/// We require that either:
/// - The match is at the start of the text (after trimming), or
/// - The word immediately before the article is one of the known context words.
fn is_param_reference(text_lower: &str, match_start: usize) -> bool {
    let before = text_lower[..match_start].trim_end();
    if before.is_empty() {
        return true;
    }
    // Get the last word before the article
    if let Some(last_word) = before.rsplit_once(|c: char| !c.is_alphanumeric()).map(|(_, w)| w) {
        DOC_CONTEXT_WORDS.contains(&last_word)
    } else {
        // `before` is a single word
        DOC_CONTEXT_WORDS.contains(&before)
    }
}

impl<'a, 'ast> Visit<'ast> for IndefiniteArticleVisitor<'a> {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        let param_names = extract_param_names(&node.sig);
        if !param_names.is_empty() {
            if let Some((line, text)) = doc_comment_text(&node.attrs) {
                let text_lower = text.to_lowercase();
                for param in &param_names {
                    let param_lower = param.to_lowercase();
                    for article in &["a ", "an "] {
                        let pattern = format!("{}{}", article, param_lower);
                        let mut search_from = 0;
                        while let Some(pos) = text_lower[search_from..].find(&pattern) {
                            let abs_pos = search_from + pos;
                            let after_pos = abs_pos + pattern.len();
                            // Check word boundary before the article
                            let word_boundary_before = abs_pos == 0
                                || !text_lower.as_bytes()[abs_pos - 1].is_ascii_alphanumeric();
                            // Check word boundary after the param name
                            let word_boundary_after = after_pos >= text_lower.len()
                                || !text_lower.as_bytes()[after_pos].is_ascii_alphanumeric();

                            if word_boundary_before
                                && word_boundary_after
                                && is_param_reference(&text_lower, abs_pos)
                            {
                                self.violations.push(Violation {
                                    discipline: "comment",
                                    rule: "indefinite_article",
                                    message: format!(
                                        "Doc comment uses indefinite article with parameter '{}': consider using 'the {}' instead",
                                        param, param
                                    ),
                                    location: Location {
                                        file: self.file.path.clone(),
                                        line,
                                        column: 1,
                                        length: None,
                                    },
                                    suggestion: Some(format!(
                                        "Use 'the {}' instead of '{}{}'",
                                        param, article, param
                                    )),
                                    fix: None,
                                    auto_fixable: false,
                                });
                            }
                            search_from = abs_pos + 1;
                        }
                    }
                }
            }
        }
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
    fn test_doc_comment_first_sentence() {
        let source = r#"
/// Processes the input value and returns a result.
fn process(value: i32) -> i32 {
    value * 2
}
"#;

        let file = parse_source(source);
        let discipline = CommentDiscipline::default();
        let violations = discipline.check(&file);

        // Concise first sentence should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_doc_comment_with_when() {
        let source = r#"
/// Use this function when you need to double a value.
fn double(value: i32) -> i32 {
    value * 2
}
"#;

        let file = parse_source(source);
        let discipline = CommentDiscipline::default();
        let violations = discipline.check(&file);

        // Explaining "when" to use should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_definite_article() {
        let source = r#"
/// Processes the value and returns the result.
fn process(value: i32) -> i32 {
    value * 2
}
"#;

        let file = parse_source(source);
        let discipline = CommentDiscipline::default();
        let violations = discipline.check(&file);

        // Using "the" for parameters should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_long_first_sentence_violation() {
        // Build a doc comment whose first sentence (before the period) exceeds 150 chars.
        let long_sentence = format!(
            "/// This function does an extraordinarily complicated series of transformations and validations on the input data which makes it absolutely necessary to describe in great detail what happens internally.{}",
            ""
        );
        let source = format!(
            "{}\nfn long_doc() {{}}\n",
            long_sentence
        );

        let file = parse_source(&source);
        let discipline = CommentDiscipline::default();
        let violations = discipline.check(&file);

        // The first sentence is >150 chars, should flag
        assert!(
            violations.iter().any(|v| v.rule == "doc_comment_length"),
            "Expected a doc_comment_length violation but got: {:?}",
            violations
        );
    }

    #[test]
    fn test_indefinite_article_for_param_violation() {
        let source = r#"
/// Processes a value and returns result.
fn process(value: i32) -> i32 {
    value * 2
}
"#;

        let file = parse_source(source);
        let discipline = CommentDiscipline::default();
        let violations = discipline.check(&file);

        assert!(
            violations.iter().any(|v| v.rule == "indefinite_article"),
            "Expected an indefinite_article violation but got: {:?}",
            violations
        );
    }
}
