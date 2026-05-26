//! SARIF output formatting (SARIF 2.1.0)

use crate::Violation;
use serde::Serialize;

#[derive(Serialize)]
struct SarifReport {
    #[serde(rename = "$schema")]
    schema: String,
    version: String,
    runs: Vec<SarifRun>,
}

#[derive(Serialize)]
struct SarifRun {
    tool: SarifTool,
    results: Vec<SarifResult>,
}

#[derive(Serialize)]
struct SarifTool {
    driver: SarifDriver,
}

#[derive(Serialize)]
struct SarifDriver {
    name: String,
    version: String,
    #[serde(rename = "informationUri")]
    information_uri: String,
}

#[derive(Serialize)]
struct SarifResult {
    #[serde(rename = "ruleId")]
    rule_id: String,
    level: String,
    message: SarifMessage,
    locations: Vec<SarifLocation>,
}

#[derive(Serialize)]
struct SarifMessage {
    text: String,
}

#[derive(Serialize)]
struct SarifLocation {
    #[serde(rename = "physicalLocation")]
    physical_location: SarifPhysicalLocation,
}

#[derive(Serialize)]
struct SarifPhysicalLocation {
    #[serde(rename = "artifactLocation")]
    artifact_location: SarifArtifactLocation,
    region: SarifRegion,
}

#[derive(Serialize)]
struct SarifArtifactLocation {
    uri: String,
}

#[derive(Serialize)]
struct SarifRegion {
    #[serde(rename = "startLine")]
    start_line: usize,
    #[serde(rename = "startColumn")]
    start_column: usize,
}

pub struct SarifReporter;

impl SarifReporter {
    pub fn report(&self, violations: &[Violation]) -> String {
        let results: Vec<SarifResult> = violations.iter().map(|v| {
            SarifResult {
                rule_id: format!("{}::{}", v.discipline, v.rule),
                level: "error".to_string(),
                message: SarifMessage {
                    text: v.message.clone(),
                },
                locations: vec![SarifLocation {
                    physical_location: SarifPhysicalLocation {
                        artifact_location: SarifArtifactLocation {
                            uri: v.location.file.display().to_string(),
                        },
                        region: SarifRegion {
                            start_line: v.location.line,
                            start_column: v.location.column,
                        },
                    },
                }],
            }
        }).collect();

        let report = SarifReport {
            schema: "https://raw.githubusercontent.com/oasis-tcs/sarif-spec/master/Schemata/sarif-schema-2.1.0.json".to_string(),
            version: "2.1.0".to_string(),
            runs: vec![SarifRun {
                tool: SarifTool {
                    driver: SarifDriver {
                        name: "cars".to_string(),
                        version: env!("CARGO_PKG_VERSION").to_string(),
                        information_uri: "https://github.com/canonical/cars".to_string(),
                    },
                },
                results,
            }],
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
    fn test_sarif_report_empty() {
        let reporter = SarifReporter;
        let output = reporter.report(&[]);
        assert!(output.contains("\"version\": \"2.1.0\""));
        assert!(output.contains("\"results\": []"));
    }

    #[test]
    fn test_sarif_report_with_violation() {
        let reporter = SarifReporter;
        let violations = vec![Violation {
            discipline: "cosmetic",
            rule: "hex_case",
            message: "use lowercase".to_string(),
            location: Location {
                file: PathBuf::from("src/main.rs"),
                line: 42,
                column: 13,
                length: Some(6),
            },
            suggestion: None,
            fix: None,
            auto_fixable: true,
        }];
        let output = reporter.report(&violations);
        assert!(output.contains("\"ruleId\": \"cosmetic::hex_case\""));
        assert!(output.contains("\"startLine\": 42"));
        assert!(output.contains("\"level\": \"error\""));
    }
}
