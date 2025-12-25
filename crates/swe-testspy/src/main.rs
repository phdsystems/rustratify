//! swe-testspy CLI - Test enforcement tool

use clap::{Parser, Subcommand};
use swe_testspy::{reporter, OutputFormat, ScanConfig, Scanner, TestType};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "swe-testspy")]
#[command(about = "Test enforcement tool - detects mock violations in integration tests")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan for mock violations in test files
    Scan {
        /// Directory to scan (default: current directory)
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Output format
        #[arg(short, long, value_enum, default_value = "terminal")]
        output: OutputFormat,

        /// Exit with non-zero code if violations found
        #[arg(short, long)]
        strict: bool,

        /// Include hidden files
        #[arg(long)]
        hidden: bool,

        /// Ignore .gitignore files
        #[arg(long)]
        no_gitignore: bool,

        /// Maximum directory depth
        #[arg(long)]
        max_depth: Option<usize>,
    },

    /// List test files by type
    List {
        /// Directory to scan (default: current directory)
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Filter by test type
        #[arg(short, long, value_enum)]
        test_type: Option<TestTypeArg>,

        /// Include hidden files
        #[arg(long)]
        hidden: bool,

        /// Ignore .gitignore files
        #[arg(long)]
        no_gitignore: bool,
    },

    /// Show statistics about test files
    Stats {
        /// Directory to scan (default: current directory)
        #[arg(default_value = ".")]
        path: PathBuf,
    },
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum TestTypeArg {
    Unit,
    Integration,
    E2e,
    Contract,
    Unknown,
}

impl From<TestTypeArg> for TestType {
    fn from(arg: TestTypeArg) -> Self {
        match arg {
            TestTypeArg::Unit => TestType::Unit,
            TestTypeArg::Integration => TestType::Integration,
            TestTypeArg::E2e => TestType::E2e,
            TestTypeArg::Contract => TestType::Contract,
            TestTypeArg::Unknown => TestType::Unknown,
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Commands::Scan {
            path,
            output,
            strict,
            hidden,
            no_gitignore,
            max_depth,
        } => {
            let config = ScanConfig {
                respect_gitignore: !no_gitignore,
                include_hidden: hidden,
                max_depth,
            };

            let scanner = Scanner::with_config(config);
            let result = scanner.scan(&path);

            if let Err(e) = reporter::report(&result, output) {
                eprintln!("Error writing report: {}", e);
                return ExitCode::FAILURE;
            }

            if strict && result.has_violations() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }

        Commands::List {
            path,
            test_type,
            hidden,
            no_gitignore,
        } => {
            let config = ScanConfig {
                respect_gitignore: !no_gitignore,
                include_hidden: hidden,
                max_depth: None,
            };

            let scanner = Scanner::with_config(config);
            let files = scanner.list_test_files(&path);
            let filter = test_type.map(TestType::from);

            if let Err(e) = reporter::report_file_list(&files, filter) {
                eprintln!("Error writing list: {}", e);
                return ExitCode::FAILURE;
            }

            ExitCode::SUCCESS
        }

        Commands::Stats { path } => {
            let scanner = Scanner::new();
            let counts = scanner.count_test_files(&path);

            println!("Test File Statistics");
            println!("====================");
            println!("  Unit tests:        {}", counts.unit);
            println!("  Integration tests: {}", counts.integration);
            println!("  E2E tests:         {}", counts.e2e);
            println!("  Contract tests:    {}", counts.contract);
            println!("  Unknown:           {}", counts.unknown);
            println!("  ─────────────────────");
            println!("  Total:             {}", counts.total());

            ExitCode::SUCCESS
        }
    }
}
