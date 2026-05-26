// This file should pass naming discipline checks

struct Colour {
    r: u8,
    g: u8,
    b: u8,
}

fn cannot_process_empty_input(input: &str) -> bool {
    input.is_empty()
}

fn analyse_behaviour(data: &str) -> Result<(), Error> {
    if data.is_empty() {
        return Err(AnalysisError::EmptyInput);
    }
    Ok(())
}

enum AnalysisError {
    EmptyInput,
    InvalidData,
}

// Pattern matching with same names or first letter
fn process_point(point: Point) {
    let Point { x, y } = point;
    println!("{}, {}", x, y);
}

struct Point {
    x: i32,
    y: i32,
}

// Generic with single letter
fn identity<T>(value: T) -> T {
    value
}

// Lifetime with meaningful name
fn first_item<'slice>(items: &'slice [i32]) -> Option<&'slice i32> {
    items.first()
}
