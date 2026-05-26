//! Main analysis orchestrator

use crate::{ParsedFile, Violation, Discipline};
use crate::suppression::{parse_suppressions, filter_suppressed};

pub struct Analyzer {
    disciplines: Vec<Box<dyn Discipline>>,
}

impl Analyzer {
    pub fn new(disciplines: Vec<Box<dyn Discipline>>) -> Self {
        Self { disciplines }
    }
    
    pub fn analyze(&self, file: &ParsedFile) -> Vec<Violation> {
        let mut violations = Vec::new();
        
        for discipline in &self.disciplines {
            violations.extend(discipline.check(file));
        }

        let suppressions = parse_suppressions(&file.content);
        filter_suppressed(violations, &suppressions)
    }
}
