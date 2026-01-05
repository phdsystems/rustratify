//! Rustratify CLI - Scaffolding tool for SEA-compliant modules

mod scaffold;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "rustratify")]
#[command(about = "CLI tool for scaffolding SEA-compliant Rust modules")]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    /// Create a new SEA-compliant module
    New {
        /// Module name (e.g., "my-lib", "browser-agent")
        name: String,

        /// Output directory (defaults to current directory)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Library with service contract (API + Core)
        #[arg(long)]
        with_lib: bool,

        /// Full provider pattern (SPI + API + Core + Facade)
        #[arg(long)]
        with_provider: bool,

        /// Generate session management (implies --with-provider)
        #[arg(long)]
        with_sessions: bool,

        /// Generate event streaming (implies --with-provider)
        #[arg(long)]
        with_events: bool,
    },
}

/// Execute the CLI command
pub fn run(cli: Cli) -> scaffold::Result<()> {
    match cli.command {
        Commands::New {
            name,
            output,
            with_lib,
            with_provider,
            with_sessions,
            with_events,
        } => {
            let output_dir = output.unwrap_or_else(|| PathBuf::from("."));

            // --with-sessions or --with-events implies --with-provider
            let needs_provider = with_provider || with_sessions || with_events;

            let layers = if needs_provider {
                // Full provider pattern: SPI + API + Core + Facade
                scaffold::Layers {
                    lib: false,
                    spi: true,
                    api: true,
                    core: true,
                    facade: true,
                }
            } else if with_lib {
                // Library with service: API + Core
                scaffold::Layers {
                    lib: false,
                    spi: false,
                    api: true,
                    core: true,
                    facade: false,
                }
            } else {
                // Simple library: just lib
                scaffold::Layers {
                    lib: true,
                    spi: false,
                    api: false,
                    core: false,
                    facade: false,
                }
            };

            let features = scaffold::Features {
                sessions: with_sessions,
                events: with_events,
            };

            scaffold::create_module(&name, &output_dir, layers, features)
        }
    }
}

fn main() {
    let cli = Cli::parse();

    if let Err(e) = run(cli) {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod cli_tests {
    use super::*;
    use clap::Parser;
    use tempfile::TempDir;

    #[test]
    fn test_cli_parse_simple_new() {
        let cli = Cli::parse_from(["rustratify", "new", "my-lib"]);
        match cli.command {
            Commands::New {
                name,
                output,
                with_lib,
                with_provider,
                with_sessions,
                with_events,
            } => {
                assert_eq!(name, "my-lib");
                assert!(output.is_none());
                assert!(!with_lib);
                assert!(!with_provider);
                assert!(!with_sessions);
                assert!(!with_events);
            }
        }
    }

    #[test]
    fn test_cli_parse_with_output() {
        let cli = Cli::parse_from(["rustratify", "new", "my-lib", "-o", "/tmp/test"]);
        match cli.command {
            Commands::New { name, output, .. } => {
                assert_eq!(name, "my-lib");
                assert_eq!(output, Some(PathBuf::from("/tmp/test")));
            }
        }
    }

    #[test]
    fn test_cli_parse_with_lib() {
        let cli = Cli::parse_from(["rustratify", "new", "my-service", "--with-lib"]);
        match cli.command {
            Commands::New { with_lib, with_provider, .. } => {
                assert!(with_lib);
                assert!(!with_provider);
            }
        }
    }

    #[test]
    fn test_cli_parse_with_provider() {
        let cli = Cli::parse_from(["rustratify", "new", "my-agent", "--with-provider"]);
        match cli.command {
            Commands::New { with_lib, with_provider, .. } => {
                assert!(!with_lib);
                assert!(with_provider);
            }
        }
    }

    #[test]
    fn test_cli_parse_with_sessions() {
        let cli = Cli::parse_from(["rustratify", "new", "my-agent", "--with-sessions"]);
        match cli.command {
            Commands::New { with_sessions, with_events, .. } => {
                assert!(with_sessions);
                assert!(!with_events);
            }
        }
    }

    #[test]
    fn test_cli_parse_with_events() {
        let cli = Cli::parse_from(["rustratify", "new", "my-agent", "--with-events"]);
        match cli.command {
            Commands::New { with_sessions, with_events, .. } => {
                assert!(!with_sessions);
                assert!(with_events);
            }
        }
    }

    #[test]
    fn test_cli_parse_all_flags() {
        let cli = Cli::parse_from([
            "rustratify",
            "new",
            "full-agent",
            "--with-provider",
            "--with-sessions",
            "--with-events",
            "-o",
            "/tmp/out",
        ]);
        match cli.command {
            Commands::New {
                name,
                output,
                with_lib,
                with_provider,
                with_sessions,
                with_events,
            } => {
                assert_eq!(name, "full-agent");
                assert_eq!(output, Some(PathBuf::from("/tmp/out")));
                assert!(!with_lib);
                assert!(with_provider);
                assert!(with_sessions);
                assert!(with_events);
            }
        }
    }

    #[test]
    fn test_run_simple_library() {
        let temp_dir = TempDir::new().unwrap();
        let cli = Cli {
            command: Commands::New {
                name: "test-lib".to_string(),
                output: Some(temp_dir.path().to_path_buf()),
                with_lib: false,
                with_provider: false,
                with_sessions: false,
                with_events: false,
            },
        };

        run(cli).unwrap();

        assert!(temp_dir.path().join("test-lib").exists());
        assert!(temp_dir.path().join("test-lib/Cargo.toml").exists());
        assert!(temp_dir.path().join("test-lib/src/lib.rs").exists());
    }

    #[test]
    fn test_run_with_lib() {
        let temp_dir = TempDir::new().unwrap();
        let cli = Cli {
            command: Commands::New {
                name: "test-service".to_string(),
                output: Some(temp_dir.path().to_path_buf()),
                with_lib: true,
                with_provider: false,
                with_sessions: false,
                with_events: false,
            },
        };

        run(cli).unwrap();

        let module_dir = temp_dir.path().join("test-service");
        assert!(module_dir.join("test-service-api").exists());
        assert!(module_dir.join("test-service-core").exists());
        assert!(!module_dir.join("test-service-spi").exists());
        assert!(!module_dir.join("test-service-facade").exists());
    }

    #[test]
    fn test_run_with_provider() {
        let temp_dir = TempDir::new().unwrap();
        let cli = Cli {
            command: Commands::New {
                name: "test-agent".to_string(),
                output: Some(temp_dir.path().to_path_buf()),
                with_lib: false,
                with_provider: true,
                with_sessions: false,
                with_events: false,
            },
        };

        run(cli).unwrap();

        let module_dir = temp_dir.path().join("test-agent");
        assert!(module_dir.join("test-agent-spi").exists());
        assert!(module_dir.join("test-agent-api").exists());
        assert!(module_dir.join("test-agent-core").exists());
        assert!(module_dir.join("test-agent-facade").exists());
    }

    #[test]
    fn test_sessions_implies_provider() {
        let temp_dir = TempDir::new().unwrap();
        let cli = Cli {
            command: Commands::New {
                name: "session-agent".to_string(),
                output: Some(temp_dir.path().to_path_buf()),
                with_lib: false,
                with_provider: false, // Not set, but --with-sessions implies it
                with_sessions: true,
                with_events: false,
            },
        };

        run(cli).unwrap();

        // Should have full provider pattern even though --with-provider wasn't set
        let module_dir = temp_dir.path().join("session-agent");
        assert!(module_dir.join("session-agent-spi").exists());
        assert!(module_dir.join("session-agent-api").exists());
        assert!(module_dir.join("session-agent-core").exists());
        assert!(module_dir.join("session-agent-facade").exists());
    }

    #[test]
    fn test_events_implies_provider() {
        let temp_dir = TempDir::new().unwrap();
        let cli = Cli {
            command: Commands::New {
                name: "event-agent".to_string(),
                output: Some(temp_dir.path().to_path_buf()),
                with_lib: false,
                with_provider: false, // Not set, but --with-events implies it
                with_sessions: false,
                with_events: true,
            },
        };

        run(cli).unwrap();

        // Should have full provider pattern even though --with-provider wasn't set
        let module_dir = temp_dir.path().join("event-agent");
        assert!(module_dir.join("event-agent-spi").exists());
        assert!(module_dir.join("event-agent-facade").exists());
    }

    #[test]
    fn test_run_error_already_exists() {
        let temp_dir = TempDir::new().unwrap();

        // Create first time
        let cli1 = Cli {
            command: Commands::New {
                name: "my-lib".to_string(),
                output: Some(temp_dir.path().to_path_buf()),
                with_lib: false,
                with_provider: false,
                with_sessions: false,
                with_events: false,
            },
        };
        run(cli1).unwrap();

        // Try to create again - should fail
        let cli2 = Cli {
            command: Commands::New {
                name: "my-lib".to_string(),
                output: Some(temp_dir.path().to_path_buf()),
                with_lib: false,
                with_provider: false,
                with_sessions: false,
                with_events: false,
            },
        };
        assert!(run(cli2).is_err());
    }
}
