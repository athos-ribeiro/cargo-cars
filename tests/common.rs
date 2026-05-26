//! Shared helpers for integration tests.

use assert_cmd::Command;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

/// Create a temporary directory with a single Rust source file.
///
/// Returns the temp directory (must be kept alive for the duration of the test)
/// and the path to the created file.
pub fn setup_test_file(content: &str) -> (TempDir, PathBuf) {
    let temp = TempDir::new().unwrap();
    let test_file = temp.path().join("test.rs");
    fs::write(&test_file, content).unwrap();
    (temp, test_file)
}

/// Create a `cargo-cars` command pre-configured with the `cars` subcommand.
pub fn cars_cmd() -> Command {
    let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
    cmd.arg("cars");
    cmd
}
