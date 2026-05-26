// This file should FAIL code discipline checks

struct MyType {
    value: i32,
}

impl MyType {
    // VIOLATION: Using type name instead of Self
    fn new(value: i32) -> MyType {
        MyType { value }
    }
}

struct Point {
    x: i32,
    y: i32,
}

fn create_point() -> Point {
    // VIOLATION: Wrong field order (declaration is x, y)
    let x = 10;
    let y = 20;
    Point { y, x }
}

fn bad_collect() -> Vec<i32> {
    // VIOLATION: Using from_iter instead of collect
    Vec::from_iter((0..10).map(|x| x * 2))
}

fn empty_vec_macro() -> Vec<i32> {
    // VIOLATION: Using vec![] instead of Vec::new()
    vec![]
}

fn explicit_drop() {
    let value = String::from("hello");
    // VIOLATION: Using explicit drop() instead of scope
    drop(value);
}

fn reference_at_declaration() {
    // VIOLATION: Storing reference instead of value
    let value = &String::from("hello");
    process_ref(value);
}

fn process_ref(_s: &&String) {}

fn method_on_bracket() -> i32 {
    // VIOLATION: Method call on closing bracket
    { 42 }.abs()
}
