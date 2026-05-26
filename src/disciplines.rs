//! Discipline modules
//!
//! Each discipline implements the `Discipline` trait and provides
//! checks for specific best practices.

pub mod cosmetic;
pub mod naming;
pub mod import;
pub mod pattern_matching;
pub mod code;
pub mod error_panic;
pub mod function;
pub mod ordering;
pub mod unsafe_code;
pub mod structural;
pub mod comment;

pub use cosmetic::CosmeticDiscipline;
pub use naming::NamingDiscipline;
pub use import::ImportDiscipline;
pub use pattern_matching::PatternMatchingDiscipline;
pub use code::CodeDiscipline;
pub use error_panic::ErrorPanicDiscipline;
pub use function::FunctionDiscipline;
pub use ordering::OrderingDiscipline;
pub use unsafe_code::UnsafeDiscipline;
pub use structural::StructuralDiscipline;
pub use comment::CommentDiscipline;

use crate::config::Config;
use crate::Discipline;


/// Registry of all available disciplines
pub struct DisciplineRegistry {
    disciplines: Vec<Box<dyn Discipline>>,
}

impl DisciplineRegistry {
    pub fn with_config(config: &Config) -> Self {
        let hex_case = match config.get_discipline_option("cosmetic", "hex_case") {
            Some("any") => cosmetic::HexCase::Any,
            Some("upper") => cosmetic::HexCase::Upper,
            _ => cosmetic::HexCase::Lower,
        };
        Self {
            disciplines: vec![
                Box::new(CosmeticDiscipline { hex_case }),
                Box::new(NamingDiscipline::default()),
                Box::new(ImportDiscipline::default()),
                Box::new(PatternMatchingDiscipline::default()),
                Box::new(CodeDiscipline::default()),
                Box::new(ErrorPanicDiscipline {
                    allow_unwrap_in_tests: config
                        .get_discipline_option("error_panic", "allow_unwrap_in_tests")
                        .map(|v| v != "false")
                        .unwrap_or(true),
                }),
                Box::new(FunctionDiscipline::default()),
                Box::new(OrderingDiscipline::default()),
                Box::new(UnsafeDiscipline::default()),
                Box::new(StructuralDiscipline::default()),
                Box::new(CommentDiscipline::default()),
            ],
        }
    }
    
    /// Consume the registry and return owned disciplines.
    pub fn into_disciplines(self) -> Vec<Box<dyn Discipline>> {
        self.disciplines
    }
}


