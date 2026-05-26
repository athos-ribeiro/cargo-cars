// This file should FAIL import discipline checks

// VIOLATION: Poor grouping - should be separated by blank lines
use std::collections::HashMap;
use serde::Serialize;
use crate::config::Config;

// VIOLATION: Separate lines instead of nested form
use std::io::Read;
use std::io::Write;
use std::io::BufRead;

// VIOLATION: Missing self:: prefix for local module
use submodule::Helper;

fn main() {
    let _map: HashMap<String, i32> = HashMap::new();
}

mod submodule {
    pub struct Helper;
}
