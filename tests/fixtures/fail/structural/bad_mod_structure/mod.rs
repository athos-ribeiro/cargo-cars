// This file should FAIL structural discipline checks
// This represents a bad mod.rs file

pub mod config;

// VIOLATION: Function definition in mod.rs (should only have declarations)
pub fn process() -> i32 {
    42
}

// VIOLATION: Struct definition in mod.rs
pub struct Helper {
    value: i32,
}

// VIOLATION: Wrong placement - impl in mod.rs
impl Helper {
    pub fn new() -> Self {
        Self { value: 0 }
    }
}
