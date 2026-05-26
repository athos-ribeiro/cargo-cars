//! Integration tests for auto-fix functionality

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_auto_fix_hex_case() {
    let temp = TempDir::new().unwrap();
    let test_file = temp.path().join("test.rs");
    
    fs::write(&test_file, r#"
fn main() {
    let x = 0xABCD;
}
"#).unwrap();
    
    let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
    cmd.arg("cars").arg("--fix").arg(&test_file);
    
    cmd.assert()
        .success();
    
    let fixed = fs::read_to_string(&test_file).unwrap();
    assert!(fixed.contains("0xabcd"), "Expected hex to be lowercased after fix");
}

#[test]
fn test_fix_without_flag_no_change() {
    let temp = TempDir::new().unwrap();
    let test_file = temp.path().join("test.rs");
    
    let original = r#"
fn main() {
    let x = 0xABCD;
}
"#;
    
    fs::write(&test_file, original).unwrap();
    
    let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
    cmd.arg("cars").arg(&test_file);
    
    cmd.assert()
        .failure()
        .code(1);
    
    // File should remain unchanged
    let after = fs::read_to_string(&test_file).unwrap();
    assert_eq!(original, after);
}

#[test]
fn test_fixable_only_flag() {
    let temp = TempDir::new().unwrap();
    let test_file = temp.path().join("test.rs");
    
    fs::write(&test_file, r#"
fn main() {
    let x = 0xABCD;
}
"#).unwrap();
    
    let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
    cmd.arg("cars").arg("--fixable-only").arg(&test_file);
    
    cmd.assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("error[cosmetic::hex_case]"));
}

#[test]
fn test_fix_multiple_violations() {
    let temp = TempDir::new().unwrap();
    let test_file = temp.path().join("test.rs");
    
    fs::write(&test_file, r#"
fn main() {
    let a = 0xAB;
    let b = 0xCD;
    let c = 0xEF;
}
"#).unwrap();
    
    let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
    cmd.arg("cars").arg("--fix").arg(&test_file);
    
    cmd.assert()
        .success();
    
    let fixed = fs::read_to_string(&test_file).unwrap();
    assert!(fixed.contains("0xab"), "Expected 0xAB to be lowercased");
    assert!(fixed.contains("0xcd"), "Expected 0xCD to be lowercased");
    assert!(fixed.contains("0xef"), "Expected 0xEF to be lowercased");
}
