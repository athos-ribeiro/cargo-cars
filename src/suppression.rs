//! Suppression system for inline violation suppression.
//!
//! Supports comments of the form:
//!   // cars:disable <discipline>::<rule>   — suppress a specific rule on the next line
//!   // cars:disable <discipline>           — suppress all rules in a discipline on the next line
//!   // cars:disable                        — suppress all rules on the next line
//!
//! A suppression comment applies to the line immediately following it.

use crate::Violation;
use once_cell::sync::Lazy;
use regex::Regex;

/// A parsed suppression directive tied to a specific source line.
#[derive(Debug, Clone)]
pub struct Suppression {
    /// The line number this suppression applies to (the line *after* the comment).
    pub line: usize,
    /// If set, only suppress violations from this discipline.
    pub discipline: Option<String>,
    /// If set, only suppress violations matching this rule within the discipline.
    pub rule: Option<String>,
}

/// Regex matching `// cars:disable [discipline[::rule]]`
static SUPPRESSION_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"//\s*cars:disable(?:\s+([a-z_]+)(?:::([a-z_]+))?)?").unwrap()
});

impl Suppression {
    /// Check whether this suppression matches a given violation.
    pub fn matches(&self, violation: &Violation) -> bool {
        if violation.location.line != self.line {
            return false;
        }

        if let Some(ref disc) = self.discipline {
            if disc != violation.discipline {
                return false;
            }
        }

        if let Some(ref rule) = self.rule {
            if rule != violation.rule {
                return false;
            }
        }

        true
    }
}

/// Parse all suppression comments from source content.
///
/// Each `// cars:disable` comment suppresses violations on the *next* line.
pub fn parse_suppressions(content: &str) -> Vec<Suppression> {
    let mut suppressions = Vec::new();

    for (line_idx, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if let Some(caps) = SUPPRESSION_RE.captures(trimmed) {
            // The suppression applies to the next line (1-indexed).
            let target_line = line_idx + 2;
            let discipline = caps.get(1).map(|m| m.as_str().to_string());
            let rule = caps.get(2).map(|m| m.as_str().to_string());
            suppressions.push(Suppression {
                line: target_line,
                discipline,
                rule,
            });
        }
    }

    suppressions
}

/// Filter out violations that are suppressed by inline comments.
pub fn filter_suppressed(violations: Vec<Violation>, suppressions: &[Suppression]) -> Vec<Violation> {
    violations
        .into_iter()
        .filter(|v| !suppressions.iter().any(|s| s.matches(v)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Location;
    use std::path::PathBuf;

    fn make_violation(discipline: &'static str, rule: &'static str, line: usize) -> Violation {
        Violation {
            discipline,
            rule,
            message: String::new(),
            location: Location {
                file: PathBuf::from("test.rs"),
                line,
                column: 1,
                length: None,
            },
            suggestion: None,
            fix: None,
            auto_fixable: false,
        }
    }

    #[test]
    fn test_parse_suppression_specific_rule() {
        let source = "// cars:disable cosmetic::hex_case\nlet x = 0xABCD;\n";
        let suppressions = parse_suppressions(source);
        assert_eq!(suppressions.len(), 1);
        assert_eq!(suppressions[0].line, 2);
        assert_eq!(suppressions[0].discipline.as_deref(), Some("cosmetic"));
        assert_eq!(suppressions[0].rule.as_deref(), Some("hex_case"));
    }

    #[test]
    fn test_parse_suppression_discipline_only() {
        let source = "// cars:disable cosmetic\nlet x = 0xABCD;\n";
        let suppressions = parse_suppressions(source);
        assert_eq!(suppressions.len(), 1);
        assert_eq!(suppressions[0].discipline.as_deref(), Some("cosmetic"));
        assert_eq!(suppressions[0].rule, None);
    }

    #[test]
    fn test_parse_suppression_all() {
        let source = "// cars:disable\nlet x = 0xABCD;\n";
        let suppressions = parse_suppressions(source);
        assert_eq!(suppressions.len(), 1);
        assert_eq!(suppressions[0].discipline, None);
        assert_eq!(suppressions[0].rule, None);
    }

    #[test]
    fn test_matches_specific_rule() {
        let s = Suppression {
            line: 5,
            discipline: Some("cosmetic".to_string()),
            rule: Some("hex_case".to_string()),
        };
        assert!(s.matches(&make_violation("cosmetic", "hex_case", 5)));
        assert!(!s.matches(&make_violation("cosmetic", "hex_case", 6)));
        assert!(!s.matches(&make_violation("cosmetic", "spacing", 5)));
        assert!(!s.matches(&make_violation("naming", "hex_case", 5)));
    }

    #[test]
    fn test_matches_discipline_only() {
        let s = Suppression {
            line: 5,
            discipline: Some("cosmetic".to_string()),
            rule: None,
        };
        assert!(s.matches(&make_violation("cosmetic", "hex_case", 5)));
        assert!(s.matches(&make_violation("cosmetic", "spacing", 5)));
        assert!(!s.matches(&make_violation("naming", "generic", 5)));
    }

    #[test]
    fn test_matches_all() {
        let s = Suppression {
            line: 5,
            discipline: None,
            rule: None,
        };
        assert!(s.matches(&make_violation("cosmetic", "hex_case", 5)));
        assert!(s.matches(&make_violation("naming", "uk_spelling", 5)));
    }

    #[test]
    fn test_filter_suppressed() {
        let violations = vec![
            make_violation("cosmetic", "hex_case", 5),
            make_violation("naming", "uk_spelling", 10),
        ];
        let suppressions = vec![Suppression {
            line: 5,
            discipline: Some("cosmetic".to_string()),
            rule: None,
        }];
        let filtered = filter_suppressed(violations, &suppressions);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].rule, "uk_spelling");
    }

    #[test]
    fn test_no_suppression_no_filtering() {
        let violations = vec![make_violation("cosmetic", "hex_case", 5)];
        let filtered = filter_suppressed(violations, &[]);
        assert_eq!(filtered.len(), 1);
    }

    #[test]
    fn test_parse_multiple_suppressions() {
        let source = "// cars:disable cosmetic\nlet x = 0xAB;\n// cars:disable naming::uk_spelling\nstruct Color {}\n";
        let suppressions = parse_suppressions(source);
        assert_eq!(suppressions.len(), 2);
        assert_eq!(suppressions[0].line, 2);
        assert_eq!(suppressions[1].line, 4);
        assert_eq!(suppressions[1].rule.as_deref(), Some("uk_spelling"));
    }
}
