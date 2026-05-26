//! Integration tests for configuration system

use assert_cmd::Command;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_config_file_loading() {
    let temp = TempDir::new().unwrap();
    let config_file = temp.path().join(".cars.toml");
    let test_file = temp.path().join("test.rs");
    
    fs::write(&config_file, r#"
[cars]
disciplines = ["cosmetic", "naming"]
exclude_disciplines = []

[disciplines.cosmetic]
hex_case = "any"
"#).unwrap();
    
    fs::write(&test_file, r#"
fn main() {
    let x = 0xABCD;
}
"#).unwrap();
    
    let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
    cmd.arg("cars")
        .arg("--config")
        .arg(&config_file)
        .arg(&test_file);
    
    // With hex_case = "any", should pass
    cmd.assert()
        .success()
        .code(0);
}

#[test]
fn test_disciplines_flag() {
    let temp = TempDir::new().unwrap();
    let test_file = temp.path().join("test.rs");
    
    fs::write(&test_file, r#"
fn main() {
    let x = 0xABCD;
}
"#).unwrap();
    
    let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
    cmd.arg("cars")
        .arg("--disciplines")
        .arg("naming,import")
        .arg(&test_file);
    
    // Only naming and import enabled, cosmetic disabled
    cmd.assert()
        .success()
        .code(0);
}

#[test]
fn test_exclude_disciplines_flag() {
    let temp = TempDir::new().unwrap();
    let test_file = temp.path().join("test.rs");
    
    fs::write(&test_file, r#"
fn main() {
    let x = 0xABCD;
}
"#).unwrap();
    
    let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
    cmd.arg("cars")
        .arg("--exclude-disciplines")
        .arg("cosmetic")
        .arg(&test_file);
    
    // Cosmetic discipline excluded
    cmd.assert()
        .success()
        .code(0);
}

#[test]
fn test_quiet_mode() {
    let temp = TempDir::new().unwrap();
    let test_file = temp.path().join("test.rs");
    
    fs::write(&test_file, "fn main() {}").unwrap();
    
    let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
    cmd.arg("cars").arg("--quiet").arg(&test_file);
    
    cmd.assert()
        .success();
}
