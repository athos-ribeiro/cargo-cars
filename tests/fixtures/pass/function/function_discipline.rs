// This file should pass function discipline checks

use std::fmt::Display;

fn no_return_value() {
    // Function returning () ends with semicolon
    println!("done");
}

fn result_unit() -> Result<(), String> {
    // Result<()> with explicit Ok(())
    do_something()?;
    Ok(())
}

fn do_something() -> Result<(), String> {
    Ok(())
}

fn with_impl_trait(items: impl Iterator<Item = i32>) -> i32 {
    // Using impl Trait instead of explicit generic
    items.sum()
}

fn with_lifetime<'_>(items: &'_ [i32]) -> &'_ i32 {
    // Explicit lifetime elision with '_
    &items[0]
}

fn unused_param_explicit(_unused: i32, value: i32) -> i32 {
    // Unused parameter with _ prefix
    value * 2
}

fn display_item(item: &impl Display) {
    // impl Trait for single-use generics
    println!("{}", item);
}

fn match_returning_unit(value: i32) {
    match value {
        0 => {}  // Using {} for unit return
        1 => {
            println!("one");
        }
        _ => {}
    }
}
