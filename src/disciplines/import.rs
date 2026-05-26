//! Discipline 3: Import Organization
//!
//! This module implements checks for import best practices:
//! - No wildcard imports (except super::* in tests)
//! - Import grouping (std, external, local)
//! - Import form (nested syntax)
//! - Explicit self prefix

use crate::{Discipline, ParsedFile, Violation, Location};
use syn::spanned::Spanned;
use syn::{Item, UseTree, UsePath};

pub struct ImportDiscipline;

impl Default for ImportDiscipline {
    fn default() -> Self {
        Self
    }
}

impl Discipline for ImportDiscipline {
    fn id(&self) -> &'static str {
        "import"
    }

    fn check(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();
        violations.extend(self.check_wildcard_imports(file));
        violations.extend(self.check_import_grouping(file));
        violations.extend(self.check_self_prefix(file));
        violations.extend(self.check_import_form(file));
        violations
    }

}

/// Classify the leading segment of a use path into a group.
/// Group 0: std, core, alloc
/// Group 1: external crates
/// Group 2: self, super, crate
fn import_group(leading_segment: &str) -> usize {
    match leading_segment {
        "std" | "core" | "alloc" => 0,
        "self" | "super" | "crate" => 2,
        _ => 1,
    }
}

/// Extract the leading path segment from a UseTree.
fn leading_segment(tree: &UseTree) -> Option<String> {
    match tree {
        UseTree::Path(UsePath { ident, .. }) => Some(ident.to_string()),
        UseTree::Name(n) => Some(n.ident.to_string()),
        UseTree::Rename(r) => Some(r.ident.to_string()),
        UseTree::Glob(g) => {
            // A bare `use *;` — no leading segment
            let _ = g;
            None
        }
        UseTree::Group(_) => None,
    }
}

/// For a use tree that imports a single item via a path (no groups, no globs),
/// return (prefix, leaf_name). E.g. `use std::collections::HashMap` -> ("std::collections", "HashMap").
fn extract_single_path_prefix(tree: &UseTree) -> Option<(String, String)> {
    match tree {
        UseTree::Path(path) => {
            match &*path.tree {
                UseTree::Name(name) => {
                    Some((path.ident.to_string(), name.ident.to_string()))
                }
                UseTree::Rename(rename) => {
                    Some((path.ident.to_string(), rename.ident.to_string()))
                }
                UseTree::Path(_) => {
                    // Recurse and prepend current segment
                    if let Some((sub_prefix, leaf)) = extract_single_path_prefix(&path.tree) {
                        Some((format!("{}::{}", path.ident, sub_prefix), leaf))
                    } else {
                        None
                    }
                }
                // Group or Glob means this isn't a single-item import
                _ => None,
            }
        }
        _ => None,
    }
}

/// Check if a UseTree contains a glob (wildcard) import.
/// Returns true if a glob is found that is NOT `super::*` when `in_test` is true.
fn contains_disallowed_glob(tree: &UseTree, in_test: bool) -> Vec<proc_macro2::Span> {
    let mut spans = Vec::new();
    match tree {
        UseTree::Glob(g) => {
            // Bare `*` at top level — always flag
            spans.push(g.span());
        }
        UseTree::Path(path) => {
            // Check if this is `super::*` pattern
            if in_test && path.ident == "super" {
                if let UseTree::Glob(_) = &*path.tree {
                    // super::* in test module — allowed
                    return spans;
                }
            }
            spans.extend(contains_disallowed_glob(&path.tree, in_test));
        }
        UseTree::Group(group) => {
            for item in &group.items {
                spans.extend(contains_disallowed_glob(item, in_test));
            }
        }
        _ => {}
    }
    spans
}

/// Check if a module item has #[cfg(test)].
fn has_cfg_test(attrs: &[syn::Attribute]) -> bool {
    for attr in attrs {
        if attr.path().is_ident("cfg") {
            if let Ok(nested) = attr.parse_args::<syn::Ident>() {
                if nested == "test" {
                    return true;
                }
            }
        }
    }
    false
}

impl ImportDiscipline {
    fn check_wildcard_imports(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();
        self.check_wildcard_in_items(&file.syntax.items, false, file, &mut violations);
        violations
    }

    fn check_wildcard_in_items(
        &self,
        items: &[Item],
        in_test: bool,
        file: &ParsedFile,
        violations: &mut Vec<Violation>,
    ) {
        for item in items {
            match item {
                Item::Use(use_item) => {
                    let spans = contains_disallowed_glob(&use_item.tree, in_test);
                    for span in spans {
                        let start = span.start();
                        let (line, column) = (start.line, start.column + 1);
                        violations.push(Violation {
                            discipline: "import",
                            rule: "wildcard",
                            message: "Avoid wildcard imports; use explicit imports instead"
                                .to_string(),
                            location: Location {
                                file: file.path.clone(),
                                line,
                                column,
                                length: None,
                            },
                            suggestion: Some(
                                "Replace `*` with explicit item names".to_string(),
                            ),
                            fix: None,
                            auto_fixable: false,
                        });
                    }
                }
                Item::Mod(mod_item) => {
                    let test_mod = in_test || has_cfg_test(&mod_item.attrs);
                    if let Some((_, ref items)) = mod_item.content {
                        self.check_wildcard_in_items(items, test_mod, file, violations);
                    }
                }
                _ => {}
            }
        }
    }

    fn check_import_grouping(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        // Collect top-level use items with their group classification.
        let mut seen_groups: Vec<(usize, proc_macro2::Span)> = Vec::new();

        for item in &file.syntax.items {
            if let Item::Use(use_item) = item {
                if let Some(seg) = leading_segment(&use_item.tree) {
                    let group = import_group(&seg);
                    seen_groups.push((group, use_item.span()));
                }
            }
        }

        // Check ordering: std (0) imports should not appear after crate/self/super (2) imports.
        let mut max_group_seen: usize = 0;
        for &(group, span) in &seen_groups {
            if group < max_group_seen && max_group_seen == 2 && group == 0 {
                let start = span.start();
                violations.push(Violation {
                    discipline: "import",
                    rule: "grouping",
                    message: "std/core/alloc imports should appear before crate/self/super imports"
                        .to_string(),
                    location: Location {
                        file: file.path.clone(),
                        line: start.line,
                        column: start.column + 1,
                        length: None,
                    },
                    suggestion: Some(
                        "Move std/core/alloc imports before crate-local imports".to_string(),
                    ),
                    fix: None,
                    auto_fixable: false,
                });
            }
            if group > max_group_seen {
                max_group_seen = group;
            }
        }

        violations
    }

    /// Check that re-exports of child modules use `self::` prefix.
    /// E.g., if `mod foo;` is declared, then `use foo::Bar` should be `use self::foo::Bar`.
    fn check_self_prefix(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        // Collect names of declared child modules (those without a body)
        let child_modules: Vec<String> = file
            .syntax
            .items
            .iter()
            .filter_map(|item| {
                if let Item::Mod(m) = item {
                    if m.content.is_none() {
                        return Some(m.ident.to_string());
                    }
                }
                None
            })
            .collect();

        if child_modules.is_empty() {
            return violations;
        }

        // Check use statements that start with a child module name (not prefixed with self::)
        for item in &file.syntax.items {
            if let Item::Use(use_item) = item {
                if let Some(seg) = leading_segment(&use_item.tree) {
                    if child_modules.contains(&seg) && seg != "self" {
                        let start = use_item.span().start();
                        violations.push(Violation {
                            discipline: "import",
                            rule: "self_prefix",
                            message: format!(
                                "use `self::{}` instead of `{}` when importing from a child module",
                                seg, seg
                            ),
                            location: Location {
                                file: file.path.clone(),
                                line: start.line,
                                column: start.column + 1,
                                length: None,
                            },
                            suggestion: Some(format!(
                                "Replace `use {}::...` with `use self::{}::...`",
                                seg, seg
                            )),
                            fix: None,
                            auto_fixable: false,
                        });
                    }
                }
            }
        }

        violations
    }

    /// Check for Java-style imports that share a common prefix and could be merged.
    fn check_import_form(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();

        // Collect single-item use paths with their full prefix
        let mut path_groups: std::collections::HashMap<String, Vec<proc_macro2::Span>> =
            std::collections::HashMap::new();

        for item in &file.syntax.items {
            if let Item::Use(use_item) = item {
                if let Some((prefix, _leaf)) = extract_single_path_prefix(&use_item.tree) {
                    path_groups
                        .entry(prefix)
                        .or_default()
                        .push(use_item.span());
                }
            }
        }

        // Flag groups with 2+ entries (the 2nd and subsequent are violations)
        for (prefix, spans) in &path_groups {
            if spans.len() >= 2 {
                for span in &spans[1..] {
                    let start = span.start();
                    violations.push(Violation {
                        discipline: "import",
                        rule: "import_form",
                        message: format!(
                            "multiple imports share the prefix `{}`; merge them using nested syntax",
                            prefix
                        ),
                        location: Location {
                            file: file.path.clone(),
                            line: start.line,
                            column: start.column + 1,
                            length: None,
                        },
                        suggestion: Some(format!(
                            "Merge imports with prefix `{}` into a single `use {}::{{...}}`",
                            prefix, prefix
                        )),
                        fix: None,
                        auto_fixable: false,
                    });
                }
            }
        }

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

    #[test]
    fn test_no_wildcard_violation() {
        let source = r#"
use std::collections::*;

fn main() {}
"#;

        let file = parse_source(source);
        let discipline = ImportDiscipline::default();
        let violations = discipline.check(&file);

        // Wildcard imports should be flagged
        assert!(violations.len() >= 1);
        assert!(violations.iter().any(|v| v.rule == "wildcard"));
    }

    #[test]
    fn test_explicit_imports_pass() {
        let source = r#"
use std::collections::{HashMap, HashSet};

fn main() {}
"#;

        let file = parse_source(source);
        let discipline = ImportDiscipline::default();
        let violations = discipline.check(&file);

        // Explicit imports should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_import_grouping() {
        let source = r#"
use std::collections::HashMap;
use serde::Serialize;
use crate::config::Config;

fn main() {}
"#;

        let file = parse_source(source);
        let discipline = ImportDiscipline::default();
        let violations = discipline.check(&file);

        // Proper grouping should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_nested_import_form() {
        let source = r#"
use std::collections::{HashMap, HashSet};

fn main() {}
"#;

        let file = parse_source(source);
        let discipline = ImportDiscipline::default();
        let violations = discipline.check(&file);

        // Nested form is preferred
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_self_prefix() {
        let source = r#"
use self::submodule::MyType;

fn main() {}
"#;

        let file = parse_source(source);
        let discipline = ImportDiscipline::default();
        let violations = discipline.check(&file);

        // Explicit self prefix should pass
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_wildcard_super_in_test_allowed() {
        let source = r#"
#[cfg(test)]
mod tests {
    use super::*;

    fn helper() {}
}
"#;

        let file = parse_source(source);
        let discipline = ImportDiscipline::default();
        let violations = discipline.check(&file);

        // super::* in #[cfg(test)] module should be allowed
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_wildcard_std_violation() {
        let source = r#"
use std::collections::*;

fn main() {}
"#;

        let file = parse_source(source);
        let discipline = ImportDiscipline::default();
        let violations = discipline.check(&file);

        // std::collections::* should flag exactly 1 wildcard violation
        assert_eq!(
            violations.iter().filter(|v| v.rule == "wildcard").count(),
            1
        );
    }

    #[test]
    fn test_mixed_grouping_violation() {
        let source = r#"
use crate::config::Config;
use std::collections::HashMap;

fn main() {}
"#;

        let file = parse_source(source);
        let discipline = ImportDiscipline::default();
        let violations = discipline.check(&file);

        // std imports after crate imports should flag a grouping violation
        assert!(violations.iter().any(|v| v.rule == "grouping"));
    }

    #[test]
    fn test_self_prefix_violation() {
        let source = r#"
mod foo;
mod bar;

pub use foo::Foo;
pub use bar::Bar;
"#;

        let file = parse_source(source);
        let discipline = ImportDiscipline::default();
        let violations = discipline.check(&file);

        let self_violations: Vec<_> = violations.iter().filter(|v| v.rule == "self_prefix").collect();
        assert_eq!(self_violations.len(), 2);
    }

    #[test]
    fn test_self_prefix_pass() {
        let source = r#"
mod foo;
mod bar;

pub use self::foo::Foo;
pub use self::bar::Bar;
"#;

        let file = parse_source(source);
        let discipline = ImportDiscipline::default();
        let violations = discipline.check(&file);

        let self_violations: Vec<_> = violations.iter().filter(|v| v.rule == "self_prefix").collect();
        assert_eq!(self_violations.len(), 0);
    }

    #[test]
    fn test_import_form_java_style_violation() {
        let source = r#"
use starlark::values::AllocValue;
use starlark::values::Freeze;
use starlark::values::StarlarkValue;
"#;

        let file = parse_source(source);
        let discipline = ImportDiscipline::default();
        let violations = discipline.check(&file);

        let form_violations: Vec<_> = violations.iter().filter(|v| v.rule == "import_form").collect();
        assert_eq!(form_violations.len(), 2); // 2nd and 3rd are violations
    }

    #[test]
    fn test_import_form_nested_pass() {
        let source = r#"
use starlark::values::{AllocValue, Freeze, StarlarkValue};
"#;

        let file = parse_source(source);
        let discipline = ImportDiscipline::default();
        let violations = discipline.check(&file);

        let form_violations: Vec<_> = violations.iter().filter(|v| v.rule == "import_form").collect();
        assert_eq!(form_violations.len(), 0);
    }
}
