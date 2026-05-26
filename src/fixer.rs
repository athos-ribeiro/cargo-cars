//! Fix application engine

use crate::{Violation, TextEdit};
use std::collections::HashMap;
use std::path::PathBuf;

pub struct Fixer;

impl Fixer {
    /// Apply fixes for the given violations.
    /// Groups violations by file, applies fixes from end to start to preserve offsets.
    pub fn apply_fixes(&self, violations: Vec<Violation>) -> crate::Result<FixReport> {
        let mut fixes_applied = 0;
        let mut fixes_skipped = 0;

        // Group fixable violations by file
        let mut by_file: HashMap<PathBuf, Vec<&Violation>> = HashMap::new();
        for violation in &violations {
            if violation.fix.is_some() {
                by_file.entry(violation.location.file.clone())
                    .or_default()
                    .push(violation);
            } else {
                fixes_skipped += 1;
            }
        }

        for (path, file_violations) in by_file {
            let content = std::fs::read_to_string(&path)?;
            let mut edits: Vec<TextEdit> = Vec::new();

            for violation in file_violations {
                if let Some(ref fix) = violation.fix {
                    edits.extend(fix.edits.clone());
                    fixes_applied += 1;
                }
            }

            if !edits.is_empty() {
                let fixed_content = Self::apply_edits(&content, edits)?;
                std::fs::write(&path, fixed_content)?;
            }
        }

        Ok(FixReport {
            fixes_applied,
            fixes_skipped,
        })
    }

    /// Apply text edits to content, processing from end to start to preserve offsets.
    pub fn apply_edits(content: &str, mut edits: Vec<TextEdit>) -> crate::Result<String> {
        // Sort by start position descending
        edits.sort_by(|a, b| b.start.cmp(&a.start));

        let mut result = content.to_string();
        for edit in edits {
            if edit.start <= result.len() && edit.end <= result.len() && edit.start <= edit.end {
                result.replace_range(edit.start..edit.end, &edit.replacement);
            }
        }

        Ok(result)
    }
}

#[derive(Debug)]
pub struct FixReport {
    pub fixes_applied: usize,
    pub fixes_skipped: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apply_edits_single() {
        let content = "let x = 0xABCD;";
        let edits = vec![TextEdit {
            start: 8,
            end: 14,
            replacement: "0xabcd".to_string(),
        }];
        let result = Fixer::apply_edits(content, edits).unwrap();
        assert_eq!(result, "let x = 0xabcd;");
    }

    #[test]
    fn test_apply_edits_multiple() {
        let content = "let a = 0xAB; let b = 0xCD;";
        let edits = vec![
            TextEdit { start: 8, end: 12, replacement: "0xab".to_string() },
            TextEdit { start: 22, end: 26, replacement: "0xcd".to_string() },
        ];
        let result = Fixer::apply_edits(content, edits).unwrap();
        assert_eq!(result, "let a = 0xab; let b = 0xcd;");
    }

    #[test]
    fn test_apply_edits_empty() {
        let content = "let x = 42;";
        let edits = vec![];
        let result = Fixer::apply_edits(content, edits).unwrap();
        assert_eq!(result, "let x = 42;");
    }

    #[test]
    fn test_apply_edits_replacement_different_length() {
        let content = "vec![]";
        let edits = vec![TextEdit {
            start: 0,
            end: 6,
            replacement: "Vec::new()".to_string(),
        }];
        let result = Fixer::apply_edits(content, edits).unwrap();
        assert_eq!(result, "Vec::new()");
    }
}
