// This file should pass comment discipline checks

/// Processes the input when you need to transform data.
/// 
/// Use this function when you have raw input that needs validation
/// and transformation before use.
fn process(input: &str) -> String {
    input.to_uppercase()
}

/// Validates the configuration and returns an error if invalid.
/// 
/// Call this function to ensure the configuration is correct before
/// starting the service.
fn validate(config: &Config) -> Result<(), String> {
    if config.port == 0 {
        return Err("invalid port".to_string());
    }
    Ok(())
}

struct Config {
    port: u16,
}

/// Calculates the sum of the values.
fn calculate_sum(values: &[i32]) -> i32 {
    values.iter().sum()
}

/// Returns the first item from the list.
/// 
/// Use this when you need to get the first element
/// without consuming the iterator.
fn get_first<T>(items: &[T]) -> Option<&T> {
    items.first()
}
