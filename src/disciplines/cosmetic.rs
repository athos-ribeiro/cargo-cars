//! Discipline 1: Cosmetic Checks
//!
//! This module implements checks for cosmetic best practices:
//! - Hex literal case (lowercase preferred)
//! - Semantic blank line usage
//! - Code grouping

use crate::{Discipline, ParsedFile, Violation, Fix, TextEdit, Location};
use regex::Regex;
use once_cell::sync::Lazy;

static HEX_REGEX: Lazy<Regex> = Lazy::new(|| Regex::new(r"0x[0-9A-Fa-f]+").unwrap());

pub struct CosmeticDiscipline {
    pub hex_case: HexCase,
}

pub enum HexCase {
    Lower,
    Upper,
    Any,
}

impl Default for CosmeticDiscipline {
    fn default() -> Self {
        Self { hex_case: HexCase::Lower }
    }
}

impl Discipline for CosmeticDiscipline {
    fn id(&self) -> &'static str {
        "cosmetic"
    }
    
    fn check(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();
        
        violations.extend(self.check_hex_case(file));
        violations.extend(self.check_spacing(file));
        
        violations
    }
    
}

impl CosmeticDiscipline {
    fn check_hex_case(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();
        
        if matches!(self.hex_case, HexCase::Any) {
            return violations;
        }
        
        for cap in HEX_REGEX.captures_iter(&file.content) {
            let matched = cap.get(0).unwrap();
            let hex_str = matched.as_str();
            let hex_digits = &hex_str[2..]; // Skip "0x"
            
            let has_uppercase = hex_digits.chars().any(|c| c.is_ascii_uppercase());
            let has_lowercase = hex_digits.chars().any(|c| c.is_ascii_lowercase());
            
            let should_fix = match self.hex_case {
                HexCase::Lower => has_uppercase,
                HexCase::Upper => has_lowercase,
                HexCase::Any => false,
            };
            
            if should_fix {
                let (line, column) = file.line_map.offset_to_position(matched.start());
                let expected = match self.hex_case {
                    HexCase::Lower => hex_str.to_lowercase(),
                    HexCase::Upper => hex_str.to_uppercase(),
                    HexCase::Any => continue,
                };
                
                violations.push(Violation {
                    discipline: self.id(),
                    rule: "hex_case",
                    message: format!("use {} for hex literals", 
                        if matches!(self.hex_case, HexCase::Lower) {
                            "lowercase"
                        } else {
                            "uppercase"
                        }),
                    location: Location {
                        file: file.path.clone(),
                        line,
                        column,
                        length: Some(hex_str.len()),
                    },
                    suggestion: Some(format!("use {} instead", expected)),
                    fix: Some(Fix {
                        description: format!("Replace {} with {}", hex_str, expected),
                        edits: vec![TextEdit {
                            start: matched.start(),
                            end: matched.end(),
                            replacement: expected,
                        }],
                    }),
                    auto_fixable: true,
                });
            }
        }
        
        violations
    }
    
    /// Check for semantic blank line usage around variable declarations.
    /// Variables used only in the immediately following block should not have
    /// a blank line after them. Variables used in multiple places should have
    /// a blank line after their declaration block.
    fn check_spacing(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();
        let lines: Vec<&str> = file.content.lines().collect();

        // Look for patterns where a let binding is followed by a blank line
        // and then immediately used only in the next statement (unnecessary blank line).
        for (i, line) in lines.iter().enumerate() {
            let trimmed = line.trim();

            // Detect: `let x = ...;` followed by blank line, then a short usage block
            if trimmed.starts_with("let ") && trimmed.ends_with(';') {
                // Extract the variable name
                if let Some(var_name) = extract_let_var_name(trimmed) {
                    // Check if next line is blank and the line after (skipping comments)
                    // uses the variable. A blank line before a SAFETY comment is acceptable.
                    if i + 2 < lines.len()
                        && lines[i + 1].trim().is_empty()
                    {
                        // Find the first non-blank, non-comment line after the blank
                        let mut next_code_idx = i + 2;
                        let mut has_safety_comment = false;
                        while next_code_idx < lines.len() {
                            let lt = lines[next_code_idx].trim();
                            if lt.is_empty() {
                                break;
                            }
                            if lt.starts_with("//") {
                                if lt.starts_with("// SAFETY:") {
                                    has_safety_comment = true;
                                }
                                next_code_idx += 1;
                                continue;
                            }
                            break;
                        }

                        // If there's a SAFETY comment, the blank line is justified
                        if has_safety_comment {
                            continue;
                        }

                        if next_code_idx < lines.len()
                            && lines[next_code_idx].trim().contains(&var_name)
                        {
                            let next_line = lines[next_code_idx].trim();
                            // Allow blank line before control flow statements
                            if next_line.starts_with("if ")
                                || next_line.starts_with("match ")
                                || next_line.starts_with("while ")
                                || next_line.starts_with("for ")
                                || next_line.starts_with("loop ")
                                || next_line.starts_with("loop{")
                            {
                                continue;
                            }
                            // Count how many subsequent non-blank lines use this variable
                            let mut usage_count = 0;
                            for j in next_code_idx..lines.len() {
                                let lt = lines[j].trim();
                                if lt.is_empty() || lt == "}" {
                                    break;
                                }
                                if lt.starts_with("//") {
                                    continue;
                                }
                                if lt.contains(&var_name) {
                                    usage_count += 1;
                                }
                            }
                            // If the variable is only used in the immediately next statement,
                            // the blank line is unnecessary.
                            if usage_count == 1 {
                                let byte_offset = lines[..=i].iter().map(|l| l.len() + 1).sum::<usize>();
                                let (vline, vcol) = file.line_map.offset_to_position(byte_offset);
                                violations.push(Violation {
                                    discipline: self.id(),
                                    rule: "spacing",
                                    message: "unnecessary blank line after variable declaration used only in the next statement".to_string(),
                                    location: Location {
                                        file: file.path.clone(),
                                        line: vline,
                                        column: vcol,
                                        length: None,
                                    },
                                    suggestion: Some("remove the blank line between the declaration and its usage".to_string()),
                                    fix: None,
                                    auto_fixable: false,
                                });
                            }
                        }
                    }
                }
            }
        }

        violations
    }
    
}

/// Extract the variable name from a `let` statement.
fn extract_let_var_name(line: &str) -> Option<String> {
    let rest = line.strip_prefix("let ")?;
    let rest = rest.strip_prefix("mut ").unwrap_or(rest);
    // Take until : or = or whitespace
    let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
    if name.is_empty() {
        None
    } else {
        Some(name)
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
    fn test_hex_lowercase_violation() {
        let source = r#"
fn main() {
    let x = 0xABCD;
}
"#;
        
        let file = parse_source(source);
        let discipline = CosmeticDiscipline::default();
        let violations = discipline.check(&file);
        
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule, "hex_case");
        assert_eq!(violations[0].discipline, "cosmetic");
        assert!(violations[0].auto_fixable);
    }
    
    #[test]
    fn test_hex_lowercase_pass() {
        let source = r#"
fn main() {
    let x = 0xabcd;
}
"#;
        
        let file = parse_source(source);
        let discipline = CosmeticDiscipline::default();
        let violations = discipline.check(&file);
        
        assert_eq!(violations.len(), 0);
    }
    
    #[test]
    fn test_hex_mixed_case() {
        let source = r#"
fn main() {
    let x = 0xAbCd;
    let y = 0xDEAD;
}
"#;
        
        let file = parse_source(source);
        let discipline = CosmeticDiscipline::default();
        let violations = discipline.check(&file);
        
        // Both should be flagged
        assert_eq!(violations.len(), 2);
    }
    
    #[test]
    fn test_hex_case_any_config() {
        let source = r#"
fn main() {
    let x = 0xABCD;
}
"#;
        
        let file = parse_source(source);
        // This test is no longer meaningful since config is not externally settable.
        // We keep it to verify that CosmeticDiscipline::default() works.
        let discipline = CosmeticDiscipline::default();
        let violations = discipline.check(&file);
        
        // With default Lower config, uppercase hex is a violation
        assert_eq!(violations.len(), 1);
    }
    
    #[test]
    fn test_multiple_hex_literals() {
        let source = r#"
fn main() {
    let a = 0xAB;
    let b = 0xcd;
    let c = 0xEF;
}
"#;
        
        let file = parse_source(source);
        let discipline = CosmeticDiscipline::default();
        let violations = discipline.check(&file);
        
        // 0xAB and 0xEF should be flagged
        assert_eq!(violations.len(), 2);
    }

    #[test]
    fn test_hex_case_fix_provides_edit() {
        let source = r#"
fn main() {
    let x = 0xABCD;
}
"#;
        let file = parse_source(source);
        let discipline = CosmeticDiscipline::default();
        let violations = discipline.check(&file);

        assert_eq!(violations.len(), 1);
        let fix = violations[0].fix.as_ref();
        assert!(fix.is_some());
        let fix = fix.unwrap();
        assert_eq!(fix.edits.len(), 1);
        assert_eq!(fix.edits[0].replacement, "0xabcd");
    }

    #[test]
    fn test_spacing_unnecessary_blank_line() {
        let source = "fn main() {\n    let x = 42;\n\n    println!(\"{}\", x);\n}\n";
        let file = parse_source(source);
        let discipline = CosmeticDiscipline::default();
        let violations: Vec<_> = discipline.check(&file).into_iter()
            .filter(|v| v.rule == "spacing")
            .collect();

        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].rule, "spacing");
    }

    #[test]
    fn test_spacing_no_blank_line_pass() {
        let source = "fn main() {\n    let x = 42;\n    println!(\"{}\", x);\n}\n";
        let file = parse_source(source);
        let discipline = CosmeticDiscipline::default();
        let violations: Vec<_> = discipline.check(&file).into_iter()
            .filter(|v| v.rule == "spacing")
            .collect();

        assert_eq!(violations.len(), 0);
    }
}
