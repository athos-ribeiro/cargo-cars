// This file should FAIL naming discipline checks

struct Point {
    x: i32,
    y: i32,
}

fn process_point(point: Point) {
    // VIOLATION: Pattern match variables with different names
    let Point { x: coord_x, y: coord_y } = point;
    println!("{}, {}", coord_x, coord_y);
}

// VIOLATION: Builder doesn't follow naming convention
struct ConfigMaker {
    value: i32,
}

impl ConfigMaker {
    // VIOLATION: build() should return Result
    fn build(self) -> Config {
        Config { value: self.value }
    }
}

struct Config {
    value: i32,
}
