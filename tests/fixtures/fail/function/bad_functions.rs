// This file should FAIL function discipline checks

fn unit_return_no_semicolon() {
    // VIOLATION: Missing semicolon on statement
    println!("done")
}

fn result_unit_no_explicit_ok() -> Result<(), String> {
    // VIOLATION: Should have explicit Ok(())
    do_something()
}

fn do_something() -> Result<(), String> {
    Ok(())
}

// VIOLATION: Not using impl Trait for single-use generic
fn with_generic<T: Iterator<Item = i32>>(items: T) -> i32 {
    items.sum()
}

// VIOLATION: Not using lifetime elision
fn with_lifetime<'a>(items: &'a [i32]) -> &'a i32 {
    &items[0]
}

// VIOLATION: Unused parameter without explicit let statement
fn unused_param(unused: i32, value: i32) -> i32 {
    value * 2
}

fn match_returning_unit(value: i32) {
    match value {
        // VIOLATION: Using => () instead of => {}
        0 => (),
        1 => {
            println!("one");
        }
        _ => (),
    }
}
