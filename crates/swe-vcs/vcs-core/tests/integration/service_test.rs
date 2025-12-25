/// Integration tests for DefaultVcsService
///
/// These tests verify the async service layer wrapping Git2Provider.

use std::fs;
use std::path::Path;
use tempfile::tempdir;
use vcs_api::VcsService;
use vcs_common::{FileStatus, VcsError};
use vcs_core::{DefaultVcsService, Git2Provider};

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

#[tokio::test(flavor = "multi_thread")]
async fn test_service_open_valid_repository() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize a git repository
    init_git_repo(repo_path);

    // Create service and open repository
    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);

    let result = service.open(&repo_path.to_string_lossy()).await;
    assert!(result.is_ok(), "Should successfully open a valid git repository");
}

#[tokio::test(flavor = "multi_thread")]
async fn test_service_open_non_git_directory() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Don't initialize git - just use a regular directory
    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);

    let result = service.open(&repo_path.to_string_lossy()).await;
    assert!(result.is_err(), "Should fail to open a non-git directory");
    match result {
        Err(VcsError::NotARepository) => (),
        _ => panic!("Expected NotARepository error"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn test_service_status_clean_repository() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    init_git_repo(repo_path);

    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);
    service.open(&repo_path.to_string_lossy()).await.unwrap();

    let status = service.status().await.expect("Should get status");

    assert_eq!(status.files.len(), 0, "Clean repo should have no file changes");
    // New repos without commits show HEAD instead of a branch name
    assert!(
        status.branch == "HEAD" || status.branch == "master" || status.branch == "main",
        "Branch should be HEAD, master, or main, got: {}",
        status.branch
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn test_service_status_with_untracked_file() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    init_git_repo(repo_path);

    // Create an untracked file
    create_test_file(&repo_path.join("test.txt"), "Hello, world!");

    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);
    service.open(&repo_path.to_string_lossy()).await.unwrap();

    let status = service.status().await.expect("Should get status");

    assert_eq!(status.files.len(), 1, "Should detect 1 untracked file");
    assert_eq!(status.files[0].path, "test.txt");
    assert_eq!(status.files[0].status, FileStatus::Untracked);
    assert_eq!(status.files[0].staged, false);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_service_stage_files() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    init_git_repo(repo_path);

    // Create a test file
    create_test_file(&repo_path.join("test.txt"), "Content to stage");

    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);
    service.open(&repo_path.to_string_lossy()).await.unwrap();

    // Stage the file
    let result = service.stage(&["test.txt".to_string()]).await;
    assert!(result.is_ok(), "Should successfully stage file");

    // Check status to verify file is staged
    let status = service.status().await.expect("Should get status");
    assert_eq!(status.files.len(), 1);
    assert_eq!(status.files[0].staged, true);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_service_stage_multiple_files() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    init_git_repo(repo_path);

    // Create multiple test files
    create_test_file(&repo_path.join("file1.txt"), "Content 1");
    create_test_file(&repo_path.join("file2.txt"), "Content 2");
    create_test_file(&repo_path.join("file3.txt"), "Content 3");

    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);
    service.open(&repo_path.to_string_lossy()).await.unwrap();

    // Stage all files
    let result = service
        .stage(&[
            "file1.txt".to_string(),
            "file2.txt".to_string(),
            "file3.txt".to_string(),
        ])
        .await;
    assert!(result.is_ok(), "Should successfully stage multiple files");

    // Verify all files are staged
    let status = service.status().await.expect("Should get status");
    assert_eq!(status.files.len(), 3);
    for file in &status.files {
        assert_eq!(file.staged, true);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn test_service_commit_creates_commit() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    let repo = git2::Repository::init(repo_path).unwrap();
    configure_git_user(&repo);

    // Create and stage a file
    create_test_file(&repo_path.join("test.txt"), "Commit content");

    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);
    service.open(&repo_path.to_string_lossy()).await.unwrap();
    service.stage(&["test.txt".to_string()]).await.unwrap();

    // Create a commit
    let commit = service
        .commit("Test commit message")
        .await
        .expect("Should create commit");

    assert!(!commit.id.is_empty(), "Commit should have an ID");
    assert_eq!(commit.message, "Test commit message");
    assert_eq!(commit.author, "Test User");
    assert_eq!(commit.email, "test@example.com");
    assert!(commit.timestamp > 0, "Commit should have a timestamp");
}

#[tokio::test(flavor = "multi_thread")]
async fn test_service_commit_with_parent() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    let repo = git2::Repository::init(repo_path).unwrap();
    configure_git_user(&repo);

    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);
    service.open(&repo_path.to_string_lossy()).await.unwrap();

    // Create first commit
    create_test_file(&repo_path.join("file1.txt"), "Content 1");
    service.stage(&["file1.txt".to_string()]).await.unwrap();
    let commit1 = service.commit("First commit").await.unwrap();

    // Create second commit
    create_test_file(&repo_path.join("file2.txt"), "Content 2");
    service.stage(&["file2.txt".to_string()]).await.unwrap();
    let commit2 = service.commit("Second commit").await.unwrap();

    // Second commit should have first commit as parent
    assert_eq!(commit2.parents.len(), 1, "Second commit should have one parent");
    assert_eq!(commit2.parents[0], commit1.id, "Parent should be first commit");
}

#[tokio::test(flavor = "multi_thread")]
async fn test_service_log_returns_commits() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    let repo = git2::Repository::init(repo_path).unwrap();
    configure_git_user(&repo);

    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);
    service.open(&repo_path.to_string_lossy()).await.unwrap();

    // Create multiple commits
    for i in 1..=5 {
        create_test_file(&repo_path.join(format!("file{}.txt", i)), &format!("Content {}", i));
        service.stage(&[format!("file{}.txt", i)]).await.unwrap();
        service.commit(&format!("Commit {}", i)).await.unwrap();
    }

    // Get log with limit
    let commits = service.log(3).await.expect("Should get commit log");

    assert_eq!(commits.len(), 3, "Should return 3 commits");
    assert_eq!(commits[0].message, "Commit 5");
    assert_eq!(commits[1].message, "Commit 4");
    assert_eq!(commits[2].message, "Commit 3");
}

#[tokio::test(flavor = "multi_thread")]
async fn test_service_log_with_limit() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    let repo = git2::Repository::init(repo_path).unwrap();
    configure_git_user(&repo);

    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);
    service.open(&repo_path.to_string_lossy()).await.unwrap();

    // Create 10 commits
    for i in 1..=10 {
        create_test_file(&repo_path.join(format!("file{}.txt", i)), &format!("Content {}", i));
        service.stage(&[format!("file{}.txt", i)]).await.unwrap();
        service.commit(&format!("Commit {}", i)).await.unwrap();
    }

    // Get log with smaller limit
    let commits = service.log(5).await.expect("Should get commit log");

    assert_eq!(commits.len(), 5, "Should respect limit");
}

#[tokio::test(flavor = "multi_thread")]
async fn test_service_status_without_open() {
    let provider = Git2Provider::new();
    let service = DefaultVcsService::new(provider);

    // Try to get status without opening a repository
    let result = service.status().await;
    assert!(result.is_err(), "Should fail when no repository is opened");
    match result {
        Err(VcsError::NoRepositoryOpened) => (),
        _ => panic!("Expected NoRepositoryOpened error"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn test_service_concurrent_status_calls() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo with some files
    init_git_repo(repo_path);
    create_test_file(&repo_path.join("test.txt"), "Content");

    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);
    service.open(&repo_path.to_string_lossy()).await.unwrap();

    // Make concurrent status calls
    let (status1, status2, status3) = tokio::join!(
        service.status(),
        service.status(),
        service.status()
    );

    // All should succeed
    assert!(status1.is_ok());
    assert!(status2.is_ok());
    assert!(status3.is_ok());

    // All should have the same results
    let s1 = status1.unwrap();
    let s2 = status2.unwrap();
    let s3 = status3.unwrap();

    assert_eq!(s1.files.len(), s2.files.len());
    assert_eq!(s2.files.len(), s3.files.len());
}

#[tokio::test(flavor = "multi_thread")]
async fn test_service_end_to_end_workflow() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    let repo = git2::Repository::init(repo_path).unwrap();
    configure_git_user(&repo);

    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);

    // Open repository
    service.open(&repo_path.to_string_lossy()).await.unwrap();

    // Check initial status
    let status = service.status().await.unwrap();
    assert_eq!(status.files.len(), 0);

    // Create files
    create_test_file(&repo_path.join("file1.txt"), "Content 1");
    create_test_file(&repo_path.join("file2.txt"), "Content 2");

    // Check status - should have 2 untracked files
    let status = service.status().await.unwrap();
    assert_eq!(status.files.len(), 2);
    assert!(status.files.iter().all(|f| !f.staged));

    // Stage first file
    service.stage(&["file1.txt".to_string()]).await.unwrap();

    // Check status - should have 1 staged, 1 untracked
    let status = service.status().await.unwrap();
    assert_eq!(status.files.len(), 2);
    let staged_count = status.files.iter().filter(|f| f.staged).count();
    assert_eq!(staged_count, 1);

    // Commit staged file
    let commit = service.commit("First commit").await.unwrap();
    assert_eq!(commit.message, "First commit");

    // Check status - should have 1 untracked file
    let status = service.status().await.unwrap();
    assert_eq!(status.files.len(), 1);
    assert_eq!(status.files[0].path, "file2.txt");

    // Stage and commit second file
    service.stage(&["file2.txt".to_string()]).await.unwrap();
    let commit2 = service.commit("Second commit").await.unwrap();

    // Check log - should have 2 commits
    let log = service.log(10).await.unwrap();
    assert_eq!(log.len(), 2);
    assert_eq!(log[0].id, commit2.id);
    assert_eq!(log[1].id, commit.id);

    // Check status - should be clean
    let status = service.status().await.unwrap();
    assert_eq!(status.files.len(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_service_diff_stub() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    init_git_repo(repo_path);

    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);
    service.open(&repo_path.to_string_lossy()).await.unwrap();

    // Call diff (currently a stub)
    let diff = service.diff(None).await.unwrap();
    assert_eq!(diff.len(), 0, "Stub implementation should return empty vec");
}

#[tokio::test(flavor = "multi_thread")]
async fn test_service_unstage_stub() {
    let temp = tempdir().unwrap();
    let repo_path = temp.path();

    // Initialize git repo
    init_git_repo(repo_path);
    create_test_file(&repo_path.join("test.txt"), "Content");

    let provider = Git2Provider::new();
    let mut service = DefaultVcsService::new(provider);
    service.open(&repo_path.to_string_lossy()).await.unwrap();

    // Stage a file
    service.stage(&["test.txt".to_string()]).await.unwrap();

    // Call unstage (currently a stub that succeeds)
    let result = service.unstage(&["test.txt".to_string()]).await;
    assert!(result.is_ok(), "Stub implementation should succeed");
}
