//! Integration tests for output formats

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_console_output_format() {
    let temp = TempDir::new().unwrap();
    let test_file = temp.path().join("test.rs");
    
    fs::write(&test_file, r#"
fn main() {
    let x = 0xABCD;
}
"#).unwrap();
    
    let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
    cmd.arg("cars")
        .arg("--format")
        .arg("console")
        .arg(&test_file);
    
    cmd.assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("error[cosmetic::hex_case]"));
}

#[test]
fn test_json_output_format() {
    let temp = TempDir::new().unwrap();
    let test_file = temp.path().join("test.rs");
    
    fs::write(&test_file, r#"
fn main() {
    let x = 0xABCD;
}
"#).unwrap();
    
    let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
    cmd.arg("cars")
        .arg("--format")
        .arg("json")
        .arg(&test_file);
    
    cmd.assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("\"violations\""))
        .stdout(predicate::str::contains("\"discipline\""))
        .stdout(predicate::str::contains("cosmetic"));
}

#[test]
fn test_sarif_output_format() {
    let temp = TempDir::new().unwrap();
    let test_file = temp.path().join("test.rs");
    
    fs::write(&test_file, r#"
fn main() {
    let x = 0xABCD;
}
"#).unwrap();
    
    let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
    cmd.arg("cars")
        .arg("--format")
        .arg("sarif")
        .arg(&test_file);
    
    cmd.assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("\"$schema\""))
        .stdout(predicate::str::contains("\"runs\""));
}

#[test]
fn test_default_format_is_console() {
    let temp = TempDir::new().unwrap();
    let test_file = temp.path().join("test.rs");
    
    fs::write(&test_file, r#"
fn main() {
    let x = 0xABCD;
}
"#).unwrap();
    
    let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
    cmd.arg("cars").arg(&test_file);
    
    // Default should be console format
    cmd.assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("error["));
}

#[test]
fn test_console_location_info() {
    let temp = TempDir::new().unwrap();
    let test_file = temp.path().join("test.rs");
    
    fs::write(&test_file, r#"
fn main() {
    let x = 0xABCD;
}
"#).unwrap();
    
    let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
    cmd.arg("cars")
        .arg("--format")
        .arg("console")
        .arg(&test_file);
    
    cmd.assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("-->"))
        .stdout(predicate::str::contains("test.rs"));
}
