//! JSON output formatting

use crate::Violation;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize)]
struct JsonReport {
    version: String,
    violations: Vec<JsonViolation>,
    summary: JsonSummary,
}

#[derive(Serialize)]
struct JsonViolation {
    discipline: String,
    rule: String,
    message: String,
    location: JsonLocation,
    suggestion: Option<String>,
    auto_fixable: bool,
}

#[derive(Serialize)]
struct JsonLocation {
    file: String,
    line: usize,
    column: usize,
    length: Option<usize>,
}

#[derive(Serialize)]
struct JsonSummary {
    total: usize,
    by_discipline: HashMap<String, usize>,
    files_checked: usize,
}

pub struct JsonReporter;

impl JsonReporter {
    pub fn report(&self, violations: &[Violation]) -> String {
        let mut by_discipline: HashMap<String, usize> = HashMap::new();
        let mut files: std::collections::HashSet<String> = std::collections::HashSet::new();

        let json_violations: Vec<JsonViolation> = violations.iter().map(|v| {
            *by_discipline.entry(v.discipline.to_string()).or_insert(0) += 1;
            files.insert(v.location.file.display().to_string());
            JsonViolation {
                discipline: v.discipline.to_string(),
                rule: v.rule.to_string(),
                message: v.message.clone(),
                location: JsonLocation {
                    file: v.location.file.display().to_string(),
                    line: v.location.line,
                    column: v.location.column,
                    length: v.location.length,
                },
                suggestion: v.suggestion.clone(),
                auto_fixable: v.auto_fixable,
            }
        }).collect();

        let report = JsonReport {
            version: "1.0".to_string(),
            violations: json_violations,
            summary: JsonSummary {
                total: violations.len(),
                by_discipline,
                files_checked: files.len(),
            },
        };

        serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Violation, Location};
    use std::path::PathBuf;

    #[test]
    fn test_json_report_empty() {
        let reporter = JsonReporter;
        let output = reporter.report(&[]);
        assert!(output.contains("\"total\": 0"));
        assert!(output.contains("\"version\": \"1.0\""));
    }

    #[test]
    fn test_json_report_with_violation() {
        let reporter = JsonReporter;
        let violations = vec![Violation {
            discipline: "cosmetic",
            rule: "hex_case",
            message: "use lowercase for hex literals".to_string(),
            location: Location {
                file: PathBuf::from("test.rs"),
                line: 5,
                column: 13,
                length: Some(6),
            },
            suggestion: Some("use 0xabcd instead".to_string()),
            fix: None,
            auto_fixable: true,
        }];
        let output = reporter.report(&violations);
        assert!(output.contains("\"total\": 1"));
        assert!(output.contains("\"discipline\": \"cosmetic\""));
        assert!(output.contains("\"rule\": \"hex_case\""));
        assert!(output.contains("\"auto_fixable\": true"));
    }
}
