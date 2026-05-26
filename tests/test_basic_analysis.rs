//! Integration tests for basic analysis functionality

mod common;

use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_basic_analysis_no_violations() {
    let (_temp, test_file) = common::setup_test_file(r#"
fn main() {
    let x = 0xabcd;
    println!("Hello, world!");
}
"#);
    
    let mut cmd = common::cars_cmd();
    cmd.arg(&test_file);
    
    cmd.assert()
        .success()
        .code(0);
}

#[test]
fn test_basic_analysis_with_violations() {
    let (_temp, test_file) = common::setup_test_file(r#"
fn main() {
    let x = 0xABCD;
}
"#);
    
    let mut cmd = common::cars_cmd();
    cmd.arg(&test_file);
    
    cmd.assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("error[cosmetic::hex_case]"));
}

#[test]
fn test_help_flag() {
    let mut cmd = common::cars_cmd();
    cmd.arg("--help");
    
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Canonical Rust best practices linter"));
}

#[test]
fn test_version_flag() {
    let mut cmd = common::cars_cmd();
    cmd.arg("--version");
    
    cmd.assert()
        .success();
}

#[test]
fn test_multiple_files() {
    let temp = TempDir::new().unwrap();
    let file1 = temp.path().join("file1.rs");
    let file2 = temp.path().join("file2.rs");
    
    fs::write(&file1, "fn main() { let x = 0xabcd; }").unwrap();
    fs::write(&file2, "fn test() { let y = 0xabcd; }").unwrap();
    
    let mut cmd = common::cars_cmd();
    cmd.arg(&file1).arg(&file2);
    
    cmd.assert()
        .success()
        .code(0);
}

#[test]
fn test_directory_analysis() {
    let temp = TempDir::new().unwrap();
    let src_dir = temp.path().join("src");
    fs::create_dir(&src_dir).unwrap();
    
    let main_rs = src_dir.join("main.rs");
    fs::write(&main_rs, "fn main() { let x = 0xabcd; }").unwrap();
    
    let mut cmd = common::cars_cmd();
    cmd.arg(&src_dir);
    
    cmd.assert()
        .success();
}
