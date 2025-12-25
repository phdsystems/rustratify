//! Shell discovery and validation

use std::path::{Path, PathBuf};
use terminal_common::ShellConfig;

/// Shell discovery utilities
pub struct ShellDiscovery;

impl ShellDiscovery {
    /// Get the Nushell binary path
    ///
    /// Search order:
    /// 1. Explicit path from config
    /// 2. NUSHELL_BUNDLED_PATH environment variable
    /// 3. System PATH and common locations
    pub fn find_nushell(config: &ShellConfig) -> Result<PathBuf, String> {
        // 1. Check explicit config path - fail if specified but doesn't exist
        if let Some(ref path) = config.binary_path {
            if path.exists() {
                return Ok(path.clone());
            } else {
                return Err(format!(
                    "Specified shell binary not found: {}",
                    path.display()
                ));
            }
        }

        // 2. Check bundled path (set by Tauri backend)
        if let Ok(bundled_path) = std::env::var("NUSHELL_BUNDLED_PATH") {
            let path = PathBuf::from(&bundled_path);
            if path.exists() {
                return Ok(path);
            }
        }

        // 3. Search system locations
        let candidates = Self::nushell_candidates();
        for candidate in candidates {
            if Self::is_valid_shell(&candidate) {
                return Ok(candidate);
            }
        }

        Err("Nushell binary not found. Please install Nushell or specify binary path.".to_string())
    }

    /// Get candidate paths for Nushell
    fn nushell_candidates() -> Vec<PathBuf> {
        let mut candidates = Vec::new();

        // Check PATH first
        if let Ok(path_var) = std::env::var("PATH") {
            #[cfg(unix)]
            let separator = ':';
            #[cfg(windows)]
            let separator = ';';

            for dir in path_var.split(separator) {
                candidates.push(PathBuf::from(dir).join("nu"));
                #[cfg(windows)]
                candidates.push(PathBuf::from(dir).join("nu.exe"));
            }
        }

        // Common Unix locations
        #[cfg(unix)]
        {
            candidates.push(PathBuf::from("/usr/bin/nu"));
            candidates.push(PathBuf::from("/usr/local/bin/nu"));
            candidates.push(PathBuf::from("/opt/homebrew/bin/nu"));

            // User cargo install location
            if let Ok(home) = std::env::var("HOME") {
                candidates.push(PathBuf::from(home).join(".cargo/bin/nu"));
            }
        }

        // Common Windows locations
        #[cfg(windows)]
        {
            candidates.push(PathBuf::from(r"C:\Program Files\nu\bin\nu.exe"));
            candidates.push(PathBuf::from(r"C:\Program Files (x86)\nu\bin\nu.exe"));

            if let Ok(userprofile) = std::env::var("USERPROFILE") {
                candidates.push(PathBuf::from(&userprofile).join(r".cargo\bin\nu.exe"));
                candidates.push(PathBuf::from(&userprofile).join(r"scoop\apps\nu\current\nu.exe"));
            }
        }

        candidates
    }

    /// Validate that a path points to a working shell
    fn is_valid_shell(path: &Path) -> bool {
        if !path.exists() {
            return false;
        }

        // Try to run --version to verify it's executable
        std::process::Command::new(path)
            .arg("--version")
            .output()
            .is_ok()
    }

    /// Get shell arguments including any from config
    pub fn get_args(config: &ShellConfig) -> Vec<String> {
        config.args.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shell_candidates_not_empty() {
        let candidates = ShellDiscovery::nushell_candidates();
        assert!(!candidates.is_empty());
    }
}
