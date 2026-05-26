// This file should pass cosmetic discipline checks

fn main() {
    // Lowercase hex literals
    let hex1 = 0xabcd;
    let hex2 = 0xdead;
    let hex3 = 0xbeef;
    
    // Proper semantic spacing
    let value = 42;
    
    if value > 0 {
        println!("Positive");
    }
}

fn calculate() -> i32 {
    let x = 10;
    let y = 20;
    x + y
}
