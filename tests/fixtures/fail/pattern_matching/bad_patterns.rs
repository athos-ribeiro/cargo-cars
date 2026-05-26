// This file should FAIL pattern matching discipline checks

struct Point {
    x: i32,
    y: i32,
    z: i32,
}

fn process_point(p: Point) {
    // VIOLATION: Non-exhaustive pattern (missing z)
    let Point { x, y, .. } = p;
    println!("{}, {}", x, y);
}

fn use_ref_pattern(items: &[i32]) {
    // VIOLATION: Using &x pattern instead of |x| *x
    let _doubled: Vec<i32> = items.iter().map(|&x| x * 2).collect();
}

fn tuple_indexing(pair: (i32, i32)) {
    // VIOLATION: Using tuple indexing instead of pattern
    let x = pair.0;
    let y = pair.1;
    println!("{}, {}", x, y);
}

// VIOLATION: Pattern matching in function parameter
fn pattern_param(Point { x, y, .. }: Point) {
    println!("{}, {}", x, y);
}
