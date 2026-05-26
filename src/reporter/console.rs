//! Console output formatting

use crate::Violation;

pub struct ConsoleReporter;

impl ConsoleReporter {
    pub fn report(&self, violations: &[Violation]) {
        for violation in violations {
            println!(
                "error[{}::{}]: {}",
                violation.discipline,
                violation.rule,
                violation.message
            );
            println!("  --> {}:{}:{}", 
                violation.location.file.display(),
                violation.location.line,
                violation.location.column
            );
            if let Some(ref suggestion) = violation.suggestion {
                println!("  = help: {}", suggestion);
            }
            println!();
        }
    }
}
