// This file should pass import discipline checks

// Group 1: std/core/alloc
use std::collections::{HashMap, HashSet};
use std::io::{self, Read, Write};

// Group 2: External crates
use serde::{Deserialize, Serialize};

// Group 3: Local imports
use crate::config::Config;
use self::submodule::Helper;

fn main() {
    let _map: HashMap<String, i32> = HashMap::new();
    let _set: HashSet<String> = HashSet::new();
}

mod submodule {
    pub struct Helper;
}
