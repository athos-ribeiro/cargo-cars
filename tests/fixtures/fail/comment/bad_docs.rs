// This file should FAIL comment discipline checks

// VIOLATION: First sentence too long (exceeds 2 lines when wrapped)
/// This function processes the input value by applying a series of transformations including validation, normalization, sanitization, and final formatting before returning the result to the caller.
fn process_verbose(input: &str) -> String {
    input.to_uppercase()
}

// VIOLATION: Doesn't explain WHEN to use, only WHAT it does
/// Returns the sum of all values in the slice.
fn calculate_sum(values: &[i32]) -> i32 {
    values.iter().sum()
}

// VIOLATION: Using indefinite article "a" instead of "the"
/// Processes a configuration and returns a result.
fn validate(config: &Config) -> Result<(), String> {
    if config.port == 0 {
        return Err("invalid port".to_string());
    }
    Ok(())
}

struct Config {
    port: u16,
}

// VIOLATION: Not referring to parameter by name
/// Gets an item from the list.
fn get_item<T>(items: &[T], index: usize) -> Option<&T> {
    items.get(index)
}

// VIOLATION: First sentence is too short and uninformative
/// Does something.
fn do_something() {
    println!("done");
}
