// This file should pass error/panic discipline checks

use std::io;

enum MyError {
    Io(io::Error),
    Parse(String),
}

fn process() -> Result<(), MyError> {
    // Error messages start with verb, lowercase
    if some_condition() {
        return Err(MyError::Parse("cannot parse input".to_string()));
    }
    
    // Immediate error conversion with map_err
    read_file().map_err(MyError::Io)?;
    
    Ok(())
}

fn some_condition() -> bool {
    false
}

fn read_file() -> Result<String, io::Error> {
    Ok(String::new())
}

fn use_expect() {
    // Using expect with meaningful message instead of unwrap
    let value = Some(42).expect("value should always be present");
    println!("{}", value);
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_something() {
        // Unwrap is allowed in tests
        let value = Some(42).unwrap();
        assert_eq!(value, 42);
    }
}
