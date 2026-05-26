// This file should FAIL ordering discipline checks

// VIOLATION: Private before public
fn private_function() {}

pub fn public_function() {}

// VIOLATION: Wrong derive order (Debug before Copy)
#[derive(Debug, Copy, Clone)]
struct Point {
    // VIOLATION: Private field before public
    z: i32,
    pub x: i32,
    pub y: i32,
}

// VIOLATION: Multiple derive attributes instead of one
#[derive(Clone)]
#[derive(Debug)]
struct Config {
    value: i32,
}

// VIOLATION: impl before type definition
impl MyType {
    fn new() -> Self {
        Self
    }
}

struct MyType;

fn bad_declaration_order() {
    // VIOLATION: let mut before let
    let mut counter = 0;
    let value = 10;
    
    // VIOLATION: static after let
    static GLOBAL: i32 = 42;
    
    counter += value + GLOBAL;
}
