// This file should FAIL cosmetic discipline checks

fn main() {
    // VIOLATION: Uppercase hex literals
    let hex1 = 0xABCD;
    let hex2 = 0xDEAD;
    let hex3 = 0xBEEF;
    
    // VIOLATION: Mixed case hex
    let hex4 = 0xAbCd;
}
