// This file should pass pattern matching discipline checks

struct Point {
    x: i32,
    y: i32,
}

fn process_point(p: Point) {
    // Exhaustive matching with explicit fields
    let Point { x, y } = p;
    println!("{}, {}", x, y);
}

fn process_items(items: &[i32]) {
    // Prefer |x| *x over |&x| x
    let _doubled: Vec<i32> = items.iter().map(|x| *x * 2).collect();
}

fn process_pair(pair: (i32, i32)) {
    // Pattern destructuring instead of tuple indexing
    let (x, y) = pair;
    println!("{}, {}", x, y);
}

fn simple_param(value: i32) -> i32 {
    // Simple parameter, not pattern matched
    value * 2
}

// Closures can use pattern matching
fn with_closure() {
    let points = vec![Point { x: 1, y: 2 }];
    points.into_iter().for_each(|Point { x, y }| {
        println!("{}, {}", x, y);
    });
}
