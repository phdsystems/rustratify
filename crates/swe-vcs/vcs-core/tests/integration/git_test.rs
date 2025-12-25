/// Integration tests for Git2Provider
///
/// These tests verify the Git2Provider implementation using real git repositories
/// created with tempdir and git init (no external git CLI calls).

use std::fs;
use std::path::Path;
use tempfile::tempdir;
use vcs_common::{FileStatus, VcsError};
use vcs_core::Git2Provider;
use vcs_spi::VcsProvider;

/// Helper function to initialize a git repository in a temporary directory
fn init_git_repo(path: &Path) {
    git2::Repository::init(path).expect("Failed to init git repository");
}

/// Helper function to configure git user for commits
fn configure_git_user(repo: &git2::Repository) {
    let mut config = repo.config().expect("Failed to get config");
    config
        .set_str("user.name", "Test User")
        .expect("Failed to set user.name");
    config
        .set_str("user.email", "test@example.com")
        .expect("Failed to set user.email");
}

/// Helper function to create a test file
fn create_test_file(path: &Path, content: &str) {
    fs::write(path, content).expect("Failed to write test file");
}

#[test]
fn test_open_valid_git_repository() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize a git repository
    init_git_repo(repo_path);

    // Try to open it with Git2Provider
    let mut provider = Git2Provider::new();
    let result = provider.open(&repo_path.to_string_lossy());

    assert!(result.is_ok(), "Should successfully open a valid git repository");
}

#[test]
fn test_open_non_git_directory() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Don't initialize git - just use a regular directory
    let mut provider = Git2Provider::new();
    let result = provider.open(&repo_path.to_string_lossy());

    assert!(result.is_err(), "Should fail to open a non-git directory");
    match result {
        Err(VcsError::NotARepository) => (),
        _ => panic!("Expected NotARepository error"),
    }
}

#[test]
fn test_open_nonexistent_directory() {
    let mut provider = Git2Provider::new();
    let result = provider.open("/nonexistent/path/to/repo");

    assert!(result.is_err(), "Should fail to open a nonexistent directory");
}

#[test]
fn test_status_clean_repository() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    init_git_repo(repo_path);

    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();

    let status = provider.status().expect("Should get status");

    // Clean repo should have no files
    assert_eq!(status.files.len(), 0, "Clean repo should have no file changes");
    // New repos without commits show HEAD instead of a branch name
    assert!(
        status.branch == "HEAD" || status.branch == "master" || status.branch == "main",
        "Branch should be HEAD, master, or main, got: {}",
        status.branch
    );
}

#[test]
fn test_status_with_untracked_file() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    init_git_repo(repo_path);

    // Create an untracked file
    create_test_file(&repo_path.join("test.txt"), "Hello, world!");

    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();

    let status = provider.status().expect("Should get status");

    assert_eq!(status.files.len(), 1, "Should detect 1 untracked file");
    assert_eq!(status.files[0].path, "test.txt");
    assert_eq!(status.files[0].status, FileStatus::Untracked);
    assert_eq!(status.files[0].staged, false);
}

#[test]
fn test_status_with_modified_file() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    let repo = git2::Repository::init(repo_path).unwrap();
    configure_git_user(&repo);

    // Create, add, and commit a file
    create_test_file(&repo_path.join("test.txt"), "Initial content");

    let mut index = repo.index().unwrap();
    index.add_path(Path::new("test.txt")).unwrap();
    index.write().unwrap();

    let tree_id = index.write_tree().unwrap();
    let tree = repo.find_tree(tree_id).unwrap();
    let sig = repo.signature().unwrap();

    repo.commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[])
        .unwrap();

    // Modify the file
    create_test_file(&repo_path.join("test.txt"), "Modified content");

    // Check status
    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();

    let status = provider.status().expect("Should get status");

    assert_eq!(status.files.len(), 1, "Should detect 1 modified file");
    assert_eq!(status.files[0].path, "test.txt");
    assert_eq!(status.files[0].status, FileStatus::Modified);
    assert_eq!(status.files[0].staged, false);
}

#[test]
fn test_stage_files() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    init_git_repo(repo_path);

    // Create a test file
    create_test_file(&repo_path.join("test.txt"), "Content to stage");

    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();

    // Stage the file
    let result = provider.stage(&["test.txt".to_string()]);
    assert!(result.is_ok(), "Should successfully stage file");

    // Check status to verify file is staged
    let status = provider.status().expect("Should get status");
    assert_eq!(status.files.len(), 1);
    assert_eq!(status.files[0].path, "test.txt");
    assert_eq!(status.files[0].staged, true);
}

#[test]
fn test_stage_multiple_files() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    init_git_repo(repo_path);

    // Create multiple test files
    create_test_file(&repo_path.join("file1.txt"), "Content 1");
    create_test_file(&repo_path.join("file2.txt"), "Content 2");
    create_test_file(&repo_path.join("file3.txt"), "Content 3");

    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();

    // Stage all files
    let result = provider.stage(&[
        "file1.txt".to_string(),
        "file2.txt".to_string(),
        "file3.txt".to_string(),
    ]);
    assert!(result.is_ok(), "Should successfully stage multiple files");

    // Verify all files are staged
    let status = provider.status().expect("Should get status");
    assert_eq!(status.files.len(), 3);
    for file in &status.files {
        assert_eq!(file.staged, true);
    }
}

#[test]
fn test_stage_nonexistent_file() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    init_git_repo(repo_path);

    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();

    // Try to stage a file that doesn't exist
    let result = provider.stage(&["nonexistent.txt".to_string()]);
    assert!(result.is_err(), "Should fail to stage nonexistent file");
}

#[test]
fn test_commit_creates_commit() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    let repo = git2::Repository::init(repo_path).unwrap();
    configure_git_user(&repo);

    // Create and stage a file
    create_test_file(&repo_path.join("test.txt"), "Commit content");

    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();
    provider.stage(&["test.txt".to_string()]).unwrap();

    // Create a commit
    let commit = provider.commit("Test commit message").expect("Should create commit");

    assert!(!commit.id.is_empty(), "Commit should have an ID");
    assert_eq!(commit.message, "Test commit message");
    assert_eq!(commit.author, "Test User");
    assert_eq!(commit.email, "test@example.com");
    assert!(commit.timestamp > 0, "Commit should have a timestamp");
}

#[test]
fn test_commit_with_parent() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    let repo = git2::Repository::init(repo_path).unwrap();
    configure_git_user(&repo);

    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();

    // Create first commit
    create_test_file(&repo_path.join("file1.txt"), "Content 1");
    provider.stage(&["file1.txt".to_string()]).unwrap();
    let commit1 = provider.commit("First commit").unwrap();

    // Create second commit
    create_test_file(&repo_path.join("file2.txt"), "Content 2");
    provider.stage(&["file2.txt".to_string()]).unwrap();
    let commit2 = provider.commit("Second commit").unwrap();

    // Second commit should have first commit as parent
    assert_eq!(commit2.parents.len(), 1, "Second commit should have one parent");
    assert_eq!(commit2.parents[0], commit1.id, "Parent should be first commit");
}

#[test]
fn test_commit_without_staging_succeeds() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    let repo = git2::Repository::init(repo_path).unwrap();
    configure_git_user(&repo);

    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();

    // Create an initial commit first
    create_test_file(&repo_path.join("initial.txt"), "Initial content");
    provider.stage(&["initial.txt".to_string()]).unwrap();
    let commit1 = provider.commit("Initial commit").unwrap();

    // git2 allows empty commits (like git commit --allow-empty)
    // This is valid behavior, so we just verify it succeeds
    let commit2 = provider.commit("Empty commit").unwrap();

    assert_ne!(commit1.id, commit2.id, "Should create a new commit");
    assert_eq!(commit2.message, "Empty commit");
    assert_eq!(commit2.parents.len(), 1);
    assert_eq!(commit2.parents[0], commit1.id);
}

#[test]
fn test_log_returns_commits() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    let repo = git2::Repository::init(repo_path).unwrap();
    configure_git_user(&repo);

    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();

    // Create multiple commits
    for i in 1..=5 {
        create_test_file(&repo_path.join(format!("file{}.txt", i)), &format!("Content {}", i));
        provider.stage(&[format!("file{}.txt", i)]).unwrap();
        provider.commit(&format!("Commit {}", i)).unwrap();
    }

    // Get log with limit
    let commits = provider.log(3).expect("Should get commit log");

    assert_eq!(commits.len(), 3, "Should return 3 commits");
    assert_eq!(commits[0].message, "Commit 5");
    assert_eq!(commits[1].message, "Commit 4");
    assert_eq!(commits[2].message, "Commit 3");
}

#[test]
fn test_log_with_limit() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    let repo = git2::Repository::init(repo_path).unwrap();
    configure_git_user(&repo);

    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();

    // Create 10 commits
    for i in 1..=10 {
        create_test_file(&repo_path.join(format!("file{}.txt", i)), &format!("Content {}", i));
        provider.stage(&[format!("file{}.txt", i)]).unwrap();
        provider.commit(&format!("Commit {}", i)).unwrap();
    }

    // Get log with smaller limit
    let commits = provider.log(5).expect("Should get commit log");

    assert_eq!(commits.len(), 5, "Should respect limit");
}

#[test]
fn test_log_empty_repository() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo (no commits)
    init_git_repo(repo_path);

    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();

    // Try to get log from empty repository
    let result = provider.log(10);
    assert!(result.is_err(), "Should fail to get log from empty repository");
}

#[test]
fn test_status_without_open() {
    let provider = Git2Provider::new();

    // Try to get status without opening a repository
    let result = provider.status();
    assert!(result.is_err(), "Should fail when no repository is opened");
    match result {
        Err(VcsError::NoRepositoryOpened) => (),
        _ => panic!("Expected NoRepositoryOpened error"),
    }
}

#[test]
fn test_stage_without_open() {
    let provider = Git2Provider::new();

    // Try to stage without opening a repository
    let result = provider.stage(&["test.txt".to_string()]);
    assert!(result.is_err(), "Should fail when no repository is opened");
}

#[test]
fn test_commit_without_open() {
    let provider = Git2Provider::new();

    // Try to commit without opening a repository
    let result = provider.commit("Test commit");
    assert!(result.is_err(), "Should fail when no repository is opened");
}

#[test]
fn test_log_without_open() {
    let provider = Git2Provider::new();

    // Try to get log without opening a repository
    let result = provider.log(10);
    assert!(result.is_err(), "Should fail when no repository is opened");
}

#[test]
fn test_get_description_default() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo (creates default description)
    init_git_repo(repo_path);

    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();

    // Default description should return None
    let description = provider.get_description().expect("Should get description");
    assert!(description.is_none(), "Default git description should return None");
}

#[test]
fn test_set_and_get_description() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    init_git_repo(repo_path);

    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();

    // Set a description
    let test_desc = "My awesome repository";
    provider.set_description(test_desc).expect("Should set description");

    // Get the description back
    let description = provider.get_description().expect("Should get description");
    assert_eq!(description, Some(test_desc.to_string()));
}

#[test]
fn test_update_description() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    init_git_repo(repo_path);

    let mut provider = Git2Provider::new();
    provider.open(&repo_path.to_string_lossy()).unwrap();

    // Set initial description
    provider.set_description("First description").expect("Should set description");

    // Update description
    provider.set_description("Updated description").expect("Should update description");

    // Verify it was updated
    let description = provider.get_description().expect("Should get description");
    assert_eq!(description, Some("Updated description".to_string()));
}

#[test]
fn test_get_description_without_open() {
    let provider = Git2Provider::new();

    // Try to get description without opening a repository
    let result = provider.get_description();
    assert!(result.is_err(), "Should fail when no repository is opened");
    match result {
        Err(VcsError::NoRepositoryOpened) => (),
        _ => panic!("Expected NoRepositoryOpened error"),
    }
}

#[test]
fn test_set_description_without_open() {
    let provider = Git2Provider::new();

    // Try to set description without opening a repository
    let result = provider.set_description("Test");
    assert!(result.is_err(), "Should fail when no repository is opened");
}
