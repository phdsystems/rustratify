//! CLI-based backend for complex Git operations

use async_trait::async_trait;
use gql_common::{GqlError, Result, StashRow};
use gql_spi::{BisectResult, GitCliBackend};
use std::path::{Path, PathBuf};
use std::process::Command;

/// CLI-based Git backend for complex operations
pub struct CliBackend {
    repo_path: PathBuf,
}

impl CliBackend {
    /// Create a new CLI backend
    pub fn new(repo_path: impl AsRef<Path>) -> Self {
        Self {
            repo_path: repo_path.as_ref().to_path_buf(),
        }
    }

    fn run_git(&self, args: &[&str]) -> Result<String> {
        let output = Command::new("git")
            .args(args)
            .current_dir(&self.repo_path)
            .output()
            .map_err(|e| GqlError::git(format!("Failed to execute git: {}", e)))?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(GqlError::git(stderr.to_string()))
        }
    }
}

#[async_trait]
impl GitCliBackend for CliBackend {
    async fn rebase(&self, branch: &str, onto: &str, interactive: bool) -> Result<()> {
        let mut args = vec!["rebase"];
        if interactive {
            args.push("-i");
        }
        args.push(onto);
        args.push(branch);

        self.run_git(&args)?;
        Ok(())
    }

    async fn rebase_abort(&self) -> Result<()> {
        self.run_git(&["rebase", "--abort"])?;
        Ok(())
    }

    async fn rebase_continue(&self) -> Result<()> {
        self.run_git(&["rebase", "--continue"])?;
        Ok(())
    }

    async fn stash_push(&self, message: Option<&str>, include_untracked: bool) -> Result<String> {
        let mut args = vec!["stash", "push"];
        if include_untracked {
            args.push("-u");
        }
        if let Some(msg) = message {
            args.push("-m");
            args.push(msg);
        }

        self.run_git(&args)
    }

    async fn stash_pop(&self, index: Option<usize>) -> Result<()> {
        let mut args = vec!["stash", "pop"];
        let index_str;
        if let Some(idx) = index {
            index_str = format!("stash@{{{}}}", idx);
            args.push(&index_str);
        }

        self.run_git(&args)?;
        Ok(())
    }

    async fn stash_apply(&self, index: Option<usize>) -> Result<()> {
        let mut args = vec!["stash", "apply"];
        let index_str;
        if let Some(idx) = index {
            index_str = format!("stash@{{{}}}", idx);
            args.push(&index_str);
        }

        self.run_git(&args)?;
        Ok(())
    }

    async fn stash_drop(&self, index: Option<usize>) -> Result<()> {
        let mut args = vec!["stash", "drop"];
        let index_str;
        if let Some(idx) = index {
            index_str = format!("stash@{{{}}}", idx);
            args.push(&index_str);
        }

        self.run_git(&args)?;
        Ok(())
    }

    async fn stash_list(&self) -> Result<Vec<StashRow>> {
        let output = self.run_git(&["stash", "list", "--format=%gd|%s|%H|%ci"])?;

        let mut stashes = Vec::new();
        for (index, line) in output.lines().enumerate() {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() >= 4 {
                stashes.push(StashRow {
                    index,
                    message: parts[1].to_string(),
                    branch: None, // Could parse from message
                    commit: parts[2].to_string(),
                    date: chrono::DateTime::parse_from_str(parts[3], "%Y-%m-%d %H:%M:%S %z")
                        .map(|dt| dt.with_timezone(&chrono::Utc))
                        .unwrap_or_else(|_| chrono::Utc::now()),
                });
            }
        }

        Ok(stashes)
    }

    async fn cherry_pick(&self, commits: &[String]) -> Result<()> {
        let mut args = vec!["cherry-pick"];
        for commit in commits {
            args.push(commit);
        }

        self.run_git(&args)?;
        Ok(())
    }

    async fn cherry_pick_abort(&self) -> Result<()> {
        self.run_git(&["cherry-pick", "--abort"])?;
        Ok(())
    }

    async fn cherry_pick_continue(&self) -> Result<()> {
        self.run_git(&["cherry-pick", "--continue"])?;
        Ok(())
    }

    async fn bisect_start(&self, bad: &str, good: &str) -> Result<()> {
        self.run_git(&["bisect", "start", bad, good])?;
        Ok(())
    }

    async fn bisect_good(&self) -> Result<String> {
        self.run_git(&["bisect", "good"])
    }

    async fn bisect_bad(&self) -> Result<String> {
        self.run_git(&["bisect", "bad"])
    }

    async fn bisect_reset(&self) -> Result<()> {
        self.run_git(&["bisect", "reset"])?;
        Ok(())
    }

    async fn bisect_run(&self, command: &str) -> Result<BisectResult> {
        let output = self.run_git(&["bisect", "run", "sh", "-c", command])?;

        // Parse output to find first bad commit
        let first_bad = output
            .lines()
            .find(|line| line.contains("is the first bad commit"))
            .and_then(|line| line.split_whitespace().next())
            .unwrap_or("unknown")
            .to_string();

        Ok(BisectResult {
            first_bad_commit: first_bad,
            steps: output.lines().filter(|l| l.starts_with("Bisecting:")).count(),
            output,
        })
    }

    async fn merge(&self, branch: &str, no_ff: bool, message: Option<&str>) -> Result<()> {
        let mut args = vec!["merge"];
        if no_ff {
            args.push("--no-ff");
        }
        if let Some(msg) = message {
            args.push("-m");
            args.push(msg);
        }
        args.push(branch);

        self.run_git(&args)?;
        Ok(())
    }

    async fn merge_abort(&self) -> Result<()> {
        self.run_git(&["merge", "--abort"])?;
        Ok(())
    }

    async fn fetch(&self, remote: Option<&str>, prune: bool) -> Result<()> {
        let mut args = vec!["fetch"];
        if prune {
            args.push("--prune");
        }
        if let Some(r) = remote {
            args.push(r);
        }

        self.run_git(&args)?;
        Ok(())
    }

    async fn push(&self, remote: &str, branch: &str, force: bool) -> Result<()> {
        let mut args = vec!["push"];
        if force {
            args.push("--force");
        }
        args.push(remote);
        args.push(branch);

        self.run_git(&args)?;
        Ok(())
    }

    async fn pull(&self, remote: Option<&str>, rebase: bool) -> Result<()> {
        let mut args = vec!["pull"];
        if rebase {
            args.push("--rebase");
        }
        if let Some(r) = remote {
            args.push(r);
        }

        self.run_git(&args)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_backend_new() {
        let backend = CliBackend::new("/tmp/repo");
        assert_eq!(backend.repo_path.to_str(), Some("/tmp/repo"));
    }
}
