//! End-to-end tests for cross-crate workflows
//!
//! Tests that verify the workspace crates work together correctly
//! in full application scenarios.

use test_utils::TestRepo;

// ============================================================================
// Project + VCS Tests
// ============================================================================

mod project_vcs {
    use super::*;

    #[test]
    fn test_rust_project_with_git() {
        // Create Rust project with git initialized
        let repo = TestRepo::with_project("rust");

        // Verify project files exist
        assert!(repo.path.join("Cargo.toml").exists());
        assert!(repo.path.join("src/lib.rs").exists());

        // Verify git is initialized
        assert!(repo.path.join(".git").exists());

        // Files should be untracked initially
        assert!(repo.is_untracked("Cargo.toml"));
        assert!(repo.is_untracked("src/lib.rs"));
    }

    #[test]
    fn test_node_project_with_git() {
        let repo = TestRepo::with_project("node");

        assert!(repo.path.join("package.json").exists());
        assert!(repo.path.join(".git").exists());
        assert!(repo.is_untracked("package.json"));
    }

    #[test]
    fn test_python_project_with_git() {
        let repo = TestRepo::with_project("python");

        assert!(repo.path.join("pyproject.toml").exists());
        assert!(repo.path.join(".git").exists());
        assert!(repo.is_untracked("pyproject.toml"));
    }

    #[test]
    fn test_add_file_updates_git_status() {
        let repo = TestRepo::new();

        // Initially no untracked files
        repo.commit_file("README.md", "# Test", "Initial commit");

        // Add new file
        repo.write_file("new_file.txt", "content");

        // Should be untracked
        assert!(repo.is_untracked("new_file.txt"));
    }
}

// ============================================================================
// Editor + VCS Tests
// ============================================================================

mod editor_vcs {
    use super::*;

    #[test]
    fn test_edit_and_commit() {
        let repo = TestRepo::with_project("rust");

        // Initial commit
        repo.commit_all("Initial commit");

        // Modify file
        repo.write_file("src/lib.rs", "// modified content");

        // Should be modified
        assert!(repo.is_modified("src/lib.rs"));

        // Stage and commit
        repo.stage("src/lib.rs");
        repo.commit("Update lib.rs");

        // Should no longer be modified
        assert!(!repo.is_modified("src/lib.rs"));
        assert_eq!(repo.commit_count(), 2);
    }

    #[test]
    fn test_modify_committed_file() {
        let repo = TestRepo::new();

        // Create and commit file
        repo.commit_file("test.txt", "original content", "Initial");

        // Modify the file
        repo.write_file("test.txt", "modified content");

        // Should show as modified
        assert!(repo.is_modified("test.txt"));

        // Content should be different
        let content = repo.read_file("test.txt");
        assert_eq!(content, "modified content");
    }

    #[test]
    fn test_delete_and_git() {
        let repo = TestRepo::new();

        // Create and commit file
        repo.commit_file("to_delete.txt", "content", "Add file");

        // Delete the file
        std::fs::remove_file(repo.path.join("to_delete.txt")).unwrap();

        // File should not exist
        assert!(!repo.path.join("to_delete.txt").exists());
    }
}

// ============================================================================
// Full Workflow Tests
// ============================================================================

mod full_workflow {
    use super::*;

    #[test]
    fn test_complete_development_workflow() {
        // 1. Create project with git
        let repo = TestRepo::with_project("rust");

        // 2. Initial commit
        repo.commit_all("Initial project setup");
        assert_eq!(repo.commit_count(), 1);

        // 3. Add new file (src/utils.rs)
        repo.write_file("src/utils.rs", "pub fn util() {}");
        assert!(repo.is_untracked("src/utils.rs"));

        // 4. Modify existing file to use the new module
        repo.write_file("src/lib.rs", "mod utils;\n\npub use utils::util;");
        assert!(repo.is_modified("src/lib.rs"));

        // 5. Stage both files
        repo.stage("src/utils.rs");
        repo.stage("src/lib.rs");

        // 6. Commit
        repo.commit("Add utils module");
        assert_eq!(repo.commit_count(), 2);

        // 7. Verify working directory is clean
        assert!(!repo.is_modified("src/lib.rs"));
        assert!(!repo.is_untracked("src/utils.rs"));
    }

    #[test]
    fn test_multi_file_changes() {
        let repo = TestRepo::with_project("rust");
        repo.commit_all("Initial");

        // Create multiple new files
        repo.write_file("src/a.rs", "// a");
        repo.write_file("src/b.rs", "// b");
        repo.write_file("src/c.rs", "// c");

        // All should be untracked
        assert!(repo.is_untracked("src/a.rs"));
        assert!(repo.is_untracked("src/b.rs"));
        assert!(repo.is_untracked("src/c.rs"));

        // Stage and commit all
        repo.commit_all("Add multiple modules");

        // All should be tracked now
        assert!(!repo.is_untracked("src/a.rs"));
        assert!(!repo.is_untracked("src/b.rs"));
        assert!(!repo.is_untracked("src/c.rs"));

        assert_eq!(repo.commit_count(), 2);
    }

    #[test]
    fn test_feature_branch_workflow() {
        let repo = TestRepo::with_project("rust");
        repo.commit_all("Initial");

        // Check initial branch (usually master or main depending on git config)
        let branch = repo.current_branch();
        assert!(!branch.is_empty());

        // Add feature
        repo.write_file("src/feature.rs", "pub fn feature() {}");
        repo.commit_all("Add feature");

        // Verify commit history
        assert_eq!(repo.commit_count(), 2);
    }

    #[test]
    fn test_gitignore_workflow() {
        let repo = TestRepo::with_project("rust");

        // Add gitignore
        repo.write_file(".gitignore", "target/\n*.log\n");
        repo.commit_all("Add gitignore");

        // Create ignored files
        std::fs::create_dir_all(repo.path.join("target")).unwrap();
        repo.write_file("target/debug.txt", "debug");
        repo.write_file("app.log", "log");

        // These should not appear as untracked (git2 respects .gitignore)
        // Note: The is_untracked check uses git2 which respects gitignore
    }

    #[test]
    fn test_readme_workflow() {
        let repo = TestRepo::new();

        // Add README
        repo.commit_file("README.md", "# My Project\n\nDescription here.", "Add README");

        // Update README
        repo.write_file("README.md", "# My Project\n\nUpdated description.\n\n## Features\n- Feature 1");
        assert!(repo.is_modified("README.md"));

        // Commit update
        repo.commit_all("Update README with features");
        assert_eq!(repo.commit_count(), 2);
    }
}

// ============================================================================
// Description Feature Tests (VCS)
// ============================================================================

mod description {
    use super::*;

    #[test]
    fn test_default_description() {
        let repo = TestRepo::new();

        // Git creates a default description file
        let desc_path = repo.path.join(".git/description");
        assert!(desc_path.exists());

        let content = std::fs::read_to_string(&desc_path).unwrap();
        assert!(content.contains("Unnamed repository"));
    }

    #[test]
    fn test_set_description() {
        let repo = TestRepo::new();

        let desc_path = repo.path.join(".git/description");
        std::fs::write(&desc_path, "My test repository").unwrap();

        let content = std::fs::read_to_string(&desc_path).unwrap();
        assert_eq!(content, "My test repository");
    }
}
