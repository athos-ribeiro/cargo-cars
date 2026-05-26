// This file should FAIL naming discipline checks

// VIOLATION: US spelling instead of UK
struct Color {
    r: u8,
    g: u8,
    b: u8,
}

// VIOLATION: US spelling
fn analyze_behavior(data: &str) -> bool {
    data.is_empty()
}

// VIOLATION: Poor naming (should be verb-first)
fn input_cannot_be_processed(input: &str) -> bool {
    input.is_empty()
}

// VIOLATION: Generic type with multi-letter name
fn process<DataType>(value: DataType) -> DataType {
    value
}

// VIOLATION: Lifetime 'a is too generic
fn first<'a>(items: &'a [i32]) -> &'a i32 {
    &items[0]
}
