// This file should pass code discipline checks

struct MyType {
    value: i32,
}

impl MyType {
    fn new(value: i32) -> Self {
        // Using Self in impl block
        Self { value }
    }
    
    fn default() -> Self {
        Self { value: 0 }
    }
}

struct Point {
    x: i32,
    y: i32,
}

fn create_point() -> Point {
    // Struct population in same order as declaration
    // Using field shorthand
    let x = 10;
    let y = 20;
    Point { x, y }
}

fn collect_example() -> Vec<i32> {
    // Prefer .collect() over Vec::from_iter()
    (0..10).map(|x| x * 2).collect()
}

fn empty_vec() -> Vec<i32> {
    // Vec::new() for empty vectors
    Vec::new()
}

fn scoped_mutability() -> i32 {
    // Scoped mutability pattern
    let x = {
        let mut temp = 0;
        temp += 1;
        temp += 2;
        temp
    };
    x
}

fn drop_with_scope(mutex: &std::sync::Mutex<i32>) {
    // Use scope instead of explicit drop
    {
        let _lock = mutex.lock().expect("lock poisoned");
        // do work
    }
    // lock released
}

fn reference_at_call_site() {
    let value = String::from("hello");
    // Take reference at call site, not at declaration
    process_string(&value);
}

fn process_string(_s: &str) {}
