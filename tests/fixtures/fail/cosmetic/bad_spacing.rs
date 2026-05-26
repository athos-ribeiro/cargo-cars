// This file should FAIL cosmetic discipline checks

fn bad_spacing() {
    // VIOLATION: Improper blank line usage
    let value = 42;

    // Used immediately - shouldn't have blank line before
    println!("{}", value);
}

fn another_violation() {
    // VIOLATION: Variable used across sections but no blank line
    let config = load_config();
    let result = process(&config);
    validate(&config, result);
}

fn load_config() -> i32 { 0 }
fn process(_c: &i32) -> i32 { 0 }
fn validate(_c: &i32, _r: i32) {}
