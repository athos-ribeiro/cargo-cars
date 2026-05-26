// This file should FAIL import discipline checks

// VIOLATION: Wildcard imports
use std::collections::*;

// VIOLATION: No grouping - mixing std and local
use std::io::Read;
use crate::config::Config;
use std::io::Write;

fn main() {
    let _map: HashMap<String, i32> = HashMap::new();
}
