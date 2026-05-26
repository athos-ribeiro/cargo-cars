// This file should pass ordering discipline checks

// Public items before private
pub fn public_function() {}

fn private_function() {}

// Derive order: Copy first, stdlib (lexicographic), third-party
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
struct Point {
    // Public fields before private
    pub x: i32,
    pub y: i32,
    z: i32,
}

struct Config {
    pub host: String,
    pub port: u16,
    timeout: u64,
}

// Type definition before impl
impl Point {
    fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
}

fn declaration_order() {
    // const -> static -> let -> let mut
    const MAX: i32 = 100;
    static GLOBAL: i32 = 42;
    let value = 10;
    let mut counter = 0;
    
    counter += value;
    println!("{}", counter + MAX + GLOBAL);
}
