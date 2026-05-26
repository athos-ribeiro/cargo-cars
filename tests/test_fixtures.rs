//! Fixture-based integration tests
//!
//! These tests automatically run the linter against all fixtures
//! in the pass and fail directories.

use assert_cmd::Command;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

fn get_fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

#[test]
fn test_all_pass_fixtures() {
    let pass_dir = get_fixtures_dir().join("pass");
    
    if !pass_dir.exists() {
        panic!("Pass fixtures directory does not exist: {:?}", pass_dir);
    }
    
    let mut fixture_count = 0;
    
    for entry in WalkDir::new(&pass_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
    {
        fixture_count += 1;
        let path = entry.path();
        
        println!("Testing pass fixture: {:?}", path);
        
        let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
        cmd.arg("cars").arg(path);
        
        // Pass fixtures should not generate any violations
        cmd.assert()
            .success()
            .code(0);
    }
    
    // Ensure we actually tested some fixtures
    assert!(fixture_count > 0, "No pass fixtures found!");
    println!("Tested {} pass fixtures", fixture_count);
}

#[test]
fn test_all_fail_fixtures() {
    let fail_dir = get_fixtures_dir().join("fail");
    
    if !fail_dir.exists() {
        panic!("Fail fixtures directory does not exist: {:?}", fail_dir);
    }
    
    let mut fixture_count = 0;
    
    for entry in WalkDir::new(&fail_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
    {
        fixture_count += 1;
        let path = entry.path();
        
        println!("Testing fail fixture: {:?}", path);
        
        let mut cmd = Command::cargo_bin("cargo-cars").unwrap();
        cmd.arg("cars").arg(path);
        
        // Fail fixtures should generate violations (exit code 1)
        cmd.assert()
            .failure()
            .code(1);
    }
    
    // Ensure we actually tested some fixtures
    assert!(fixture_count > 0, "No fail fixtures found!");
    println!("Tested {} fail fixtures", fixture_count);
}

#[test]
fn test_pass_fixtures_by_discipline() {
    let disciplines = [
        "cosmetic",
        "naming",
        "import",
        "pattern_matching",
        "code",
        "error_panic",
        "function",
        "ordering",
        "unsafe_code",
        "structural",
        "comment",
    ];
    
    for discipline in &disciplines {
        let discipline_dir = get_fixtures_dir().join("pass").join(discipline);
        
        if !discipline_dir.exists() {
            println!("Warning: No pass fixtures for discipline: {}", discipline);
            continue;
        }
        
        let fixture_count = WalkDir::new(&discipline_dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
            .count();
        
        assert!(
            fixture_count > 0,
            "Discipline {} should have at least one pass fixture",
            discipline
        );
        
        println!("Discipline {} has {} pass fixtures", discipline, fixture_count);
    }
}

#[test]
fn test_fail_fixtures_by_discipline() {
    let disciplines = [
        "cosmetic",
        "naming",
        "import",
        "pattern_matching",
        "code",
        "error_panic",
        "function",
        "ordering",
        "unsafe_code",
        "structural",
        "comment",
    ];
    
    for discipline in &disciplines {
        let discipline_dir = get_fixtures_dir().join("fail").join(discipline);
        
        if !discipline_dir.exists() {
            println!("Warning: No fail fixtures for discipline: {}", discipline);
            continue;
        }
        
        let fixture_count = WalkDir::new(&discipline_dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
            .count();
        
        assert!(
            fixture_count > 0,
            "Discipline {} should have at least one fail fixture",
            discipline
        );
        
        println!("Discipline {} has {} fail fixtures", discipline, fixture_count);
    }
}
