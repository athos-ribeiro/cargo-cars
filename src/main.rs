//! CARS - Canonical Rust Best Practices Linter
//! CLI entry point

use clap::{Parser, ValueEnum};
use std::path::PathBuf;
use cargo_cars::{ParsedFile, LineMap, CarsError};
use cargo_cars::config::Config;
use cargo_cars::disciplines::DisciplineRegistry;
use cargo_cars::analyzer::Analyzer;
use cargo_cars::reporter::console::ConsoleReporter;
use cargo_cars::reporter::json::JsonReporter;
use cargo_cars::reporter::sarif::SarifReporter;
use cargo_cars::fixer::Fixer;
use walkdir::WalkDir;

#[derive(Parser)]
#[command(name = "cargo")]
#[command(bin_name = "cargo")]
enum Cargo {
    Cars(Args),
}

#[derive(Parser)]
#[command(version, about = "Canonical Rust best practices linter")]
struct Args {
    /// Files or directories to analyze
    #[arg(value_name = "PATH")]
    paths: Vec<PathBuf>,
    
    /// Disciplines to check (comma-separated)
    #[arg(long, use_value_delimiter = true)]
    disciplines: Vec<String>,
    
    /// Disciplines to exclude (comma-separated)
    #[arg(long, use_value_delimiter = true)]
    exclude_disciplines: Vec<String>,
    
    /// Output format
    #[arg(long, value_enum, default_value = "console")]
    format: CliOutputFormat,
    
    /// Apply auto-fixes
    #[arg(long)]
    fix: bool,
    
    /// Show only fixable violations
    #[arg(long)]
    fixable_only: bool,
    
    /// Configuration file path
    #[arg(long)]
    config: Option<PathBuf>,
    
    /// Quiet mode (errors only)
    #[arg(short, long)]
    quiet: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum CliOutputFormat {
    Console,
    Json,
    Sarif,
}

fn collect_rust_files(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for path in paths {
        if path.is_file() && path.extension().map_or(false, |e| e == "rs") {
            files.push(path.clone());
        } else if path.is_dir() {
            for entry in WalkDir::new(path)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
            {
                // Skip target directory
                let path_str = entry.path().display().to_string();
                if !path_str.contains("/target/") && !path_str.contains("\\target\\") {
                    files.push(entry.path().to_path_buf());
                }
            }
        }
    }
    files
}

fn parse_file(path: &PathBuf) -> Result<ParsedFile, CarsError> {
    let content = std::fs::read_to_string(path)?;
    let syntax = syn::parse_file(&content)
        .map_err(|e| CarsError::ParseError(format!("{}: {}", path.display(), e)))?;
    let line_map = LineMap::new(&content);
    Ok(ParsedFile {
        path: path.clone(),
        content,
        syntax,
        line_map,
    })
}

fn main() {
    let Cargo::Cars(args) = Cargo::parse();

    // Load configuration
    let mut config = if let Some(ref config_path) = args.config {
        Config::load(config_path).unwrap_or_else(|e| {
            eprintln!("Warning: failed to load config: {}", e);
            Config::default()
        })
    } else if let Some(workspace_config) = Config::find_workspace_config() {
        Config::load(&workspace_config).unwrap_or_else(|_| Config::default())
    } else {
        Config::default()
    };

    // Apply CLI overrides
    if !args.disciplines.is_empty() {
        config.disciplines = args.disciplines;
    }
    if !args.exclude_disciplines.is_empty() {
        config.exclude_disciplines = args.exclude_disciplines;
    }

    // Build disciplines based on config
    let registry = DisciplineRegistry::with_config(&config);
    let disciplines: Vec<Box<dyn cargo_cars::Discipline>> = registry.into_disciplines()
        .into_iter()
        .filter(|d| config.should_check_discipline(d.id()))
        .collect();
    let analyzer = Analyzer::new(disciplines);

    // Determine paths to analyze
    let paths = if args.paths.is_empty() {
        vec![PathBuf::from(".")]
    } else {
        args.paths
    };

    let files = collect_rust_files(&paths);

    if files.is_empty() {
        if !args.quiet {
            println!("No Rust files found to analyze.");
        }
        std::process::exit(0);
    }

    // Analyze files
    let mut all_violations = Vec::new();
    let mut parse_errors = 0;

    for file_path in &files {
        match parse_file(file_path) {
            Ok(parsed) => {
                let violations = analyzer.analyze(&parsed);
                all_violations.extend(violations);
            }
            Err(e) => {
                if !args.quiet {
                    eprintln!("Error parsing {}: {}", file_path.display(), e);
                }
                parse_errors += 1;
            }
        }
    }

    // Filter to fixable only if requested
    if args.fixable_only {
        all_violations.retain(|v| v.auto_fixable);
    }

    // Apply fixes if requested
    if args.fix && !all_violations.is_empty() {
        let fixer = Fixer;
        match fixer.apply_fixes(all_violations.clone()) {
            Ok(report) => {
                if !args.quiet {
                    println!("Applied {} fixes ({} skipped)", report.fixes_applied, report.fixes_skipped);
                }
                all_violations.retain(|v| !v.auto_fixable);
            }
            Err(e) => {
                eprintln!("Error applying fixes: {}", e);
                std::process::exit(2);
            }
        }
    }

    // Report violations
    if !args.quiet {
        match args.format {
            CliOutputFormat::Console => {
                let reporter = ConsoleReporter;
                reporter.report(&all_violations);
                if !all_violations.is_empty() {
                    println!("Found {} violation(s) in {} file(s)", 
                        all_violations.len(), files.len());
                }
            }
            CliOutputFormat::Json => {
                let reporter = JsonReporter;
                println!("{}", reporter.report(&all_violations));
            }
            CliOutputFormat::Sarif => {
                let reporter = SarifReporter;
                println!("{}", reporter.report(&all_violations));
            }
        }
    }

    // Exit code
    if parse_errors > 0 {
        std::process::exit(2);
    } else if !all_violations.is_empty() {
        std::process::exit(1);
    } else {
        std::process::exit(0);
    }
}
