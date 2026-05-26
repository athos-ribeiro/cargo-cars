//! Integration tests for auto-fix functionality

mod common;

use predicates::prelude::*;
use std::fs;

#[test]
fn test_auto_fix_hex_case() {
    let (_temp, test_file) = common::setup_test_file(r#"
fn main() {
    let x = 0xABCD;
}
"#);
    
    let mut cmd = common::cars_cmd();
    cmd.arg("--fix").arg(&test_file);
    
    cmd.assert()
        .success();
    
    let fixed = fs::read_to_string(&test_file).unwrap();
    assert!(fixed.contains("0xabcd"), "Expected hex to be lowercased after fix");
}

#[test]
fn test_fix_without_flag_no_change() {
    let original = r#"
fn main() {
    let x = 0xABCD;
}
"#;
    
    let (_temp, test_file) = common::setup_test_file(original);
    
    let mut cmd = common::cars_cmd();
    cmd.arg(&test_file);
    
    cmd.assert()
        .failure()
        .code(1);
    
    // File should remain unchanged
    let after = fs::read_to_string(&test_file).unwrap();
    assert_eq!(original, after);
}

#[test]
fn test_fixable_only_flag() {
    let (_temp, test_file) = common::setup_test_file(r#"
fn main() {
    let x = 0xABCD;
}
"#);
    
    let mut cmd = common::cars_cmd();
    cmd.arg("--fixable-only").arg(&test_file);
    
    cmd.assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("error[cosmetic::hex_case]"));
}

#[test]
fn test_fix_multiple_violations() {
    let (_temp, test_file) = common::setup_test_file(r#"
fn main() {
    let a = 0xAB;
    let b = 0xCD;
    let c = 0xEF;
}
"#);
    
    let mut cmd = common::cars_cmd();
    cmd.arg("--fix").arg(&test_file);
    
    cmd.assert()
        .success();
    
    let fixed = fs::read_to_string(&test_file).unwrap();
    assert!(fixed.contains("0xab"), "Expected 0xAB to be lowercased");
    assert!(fixed.contains("0xcd"), "Expected 0xCD to be lowercased");
    assert!(fixed.contains("0xef"), "Expected 0xEF to be lowercased");
}
