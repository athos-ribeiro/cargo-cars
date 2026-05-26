//! Integration tests for output formats

mod common;

use predicates::prelude::*;

#[test]
fn test_console_output_format() {
    let (_temp, test_file) = common::setup_test_file(r#"
fn main() {
    let x = 0xABCD;
}
"#);
    
    let mut cmd = common::cars_cmd();
    cmd.arg("--format")
        .arg("console")
        .arg(&test_file);
    
    cmd.assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("error[cosmetic::hex_case]"));
}

#[test]
fn test_json_output_format() {
    let (_temp, test_file) = common::setup_test_file(r#"
fn main() {
    let x = 0xABCD;
}
"#);
    
    let mut cmd = common::cars_cmd();
    cmd.arg("--format")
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
    let (_temp, test_file) = common::setup_test_file(r#"
fn main() {
    let x = 0xABCD;
}
"#);
    
    let mut cmd = common::cars_cmd();
    cmd.arg("--format")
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
    let (_temp, test_file) = common::setup_test_file(r#"
fn main() {
    let x = 0xABCD;
}
"#);
    
    let mut cmd = common::cars_cmd();
    cmd.arg(&test_file);
    
    // Default should be console format
    cmd.assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("error["));
}

#[test]
fn test_console_location_info() {
    let (_temp, test_file) = common::setup_test_file(r#"
fn main() {
    let x = 0xABCD;
}
"#);
    
    let mut cmd = common::cars_cmd();
    cmd.arg("--format")
        .arg("console")
        .arg(&test_file);
    
    cmd.assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("-->"))
        .stdout(predicate::str::contains("test.rs"));
}
