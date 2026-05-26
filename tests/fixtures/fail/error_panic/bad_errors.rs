// This file should FAIL error/panic discipline checks

use std::io;

enum MyError {
    // VIOLATION: Wrong field name (should be 'source')
    Io { err: io::Error },
    // VIOLATION: Wrong field name (should be 'reason')
    Parse { msg: String },
}

fn bad_error_message() -> Result<(), String> {
    // VIOLATION: Error message doesn't start with verb
    Err("Input is invalid".to_string())
}

fn uppercase_error() -> Result<(), String> {
    // VIOLATION: Error message starts with uppercase
    Err("Cannot process input".to_string())
}

fn no_error_conversion() -> Result<(), MyError> {
    // VIOLATION: No immediate error conversion with map_err
    read_file()?;
    Ok(())
}

fn read_file() -> Result<String, io::Error> {
    Ok(String::new())
}

fn use_unwrap() {
    // VIOLATION: Using unwrap instead of expect or ?
    let value = Some(42).unwrap();
    println!("{}", value);
}

fn unwrap_in_library() -> i32 {
    // VIOLATION: Using unwrap in non-test code
    Some(42).unwrap()
}
