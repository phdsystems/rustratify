//! Projects Backend trait and implementation

use async_trait::async_trait;
use ql_api::Result;
use crate::rows::*;
use chrono::Utc;
use uuid::Uuid;

/// Projects backend trait for dependency injection
#[async_trait]
pub trait ProjectsBackend: Send + Sync {
    /// Query issues from the project management system
    async fn query_issues(&self) -> Result<Vec<IssueRow>>;

    /// Query epics from the project management system
    async fn query_epics(&self) -> Result<Vec<EpicRow>>;

    /// Query sprints from the project management system
    async fn query_sprints(&self) -> Result<Vec<SprintRow>>;

    /// Query labels from the project management system
    async fn query_labels(&self) -> Result<Vec<LabelRow>>;

    /// Query milestones from the project management system
    async fn query_milestones(&self) -> Result<Vec<MilestoneRow>>;

    /// Query comments from the project management system
    async fn query_comments(&self, issue_id: Option<&str>) -> Result<Vec<CommentRow>>;

    /// Create a new issue
    async fn create_issue(&self, title: &str, description: Option<&str>) -> Result<String>;

    /// Assign an issue to a user
    async fn assign_issue(&self, issue_id: &str, assignee: &str) -> Result<()>;

    /// Transition an issue to a new status
    async fn transition_issue(&self, issue_id: &str, status: &str) -> Result<()>;

    /// Close an issue
    async fn close_issue(&self, issue_id: &str) -> Result<()>;

    /// Add a comment to an issue
    async fn add_comment(&self, issue_id: &str, body: &str) -> Result<String>;
}

/// Mock Projects backend implementation with sample data
pub struct MockProjectsBackend {
    issues: Vec<IssueRow>,
    epics: Vec<EpicRow>,
    sprints: Vec<SprintRow>,
    labels: Vec<LabelRow>,
    milestones: Vec<MilestoneRow>,
    comments: Vec<CommentRow>,
}

impl MockProjectsBackend {
    pub fn new() -> Self {
        let now = Utc::now().to_rfc3339();

        Self {
            issues: vec![
                IssueRow {
                    id: "PROJ-1".to_string(),
                    title: "Implement user authentication".to_string(),
                    status: "In Progress".to_string(),
                    priority: "High".to_string(),
                    assignee: "alice@example.com".to_string(),
                    reporter: "bob@example.com".to_string(),
                    created_at: now.clone(),
                    updated_at: now.clone(),
                    labels: "backend,security".to_string(),
                },
                IssueRow {
                    id: "PROJ-2".to_string(),
                    title: "Design landing page".to_string(),
                    status: "Open".to_string(),
                    priority: "Medium".to_string(),
                    assignee: "charlie@example.com".to_string(),
                    reporter: "alice@example.com".to_string(),
                    created_at: now.clone(),
                    updated_at: now.clone(),
                    labels: "frontend,design".to_string(),
                },
                IssueRow {
                    id: "PROJ-3".to_string(),
                    title: "Fix database connection pooling".to_string(),
                    status: "Closed".to_string(),
                    priority: "Critical".to_string(),
                    assignee: "bob@example.com".to_string(),
                    reporter: "charlie@example.com".to_string(),
                    created_at: now.clone(),
                    updated_at: now.clone(),
                    labels: "backend,bug".to_string(),
                },
                IssueRow {
                    id: "PROJ-4".to_string(),
                    title: "Add unit tests for API endpoints".to_string(),
                    status: "In Progress".to_string(),
                    priority: "Medium".to_string(),
                    assignee: "alice@example.com".to_string(),
                    reporter: "alice@example.com".to_string(),
                    created_at: now.clone(),
                    updated_at: now.clone(),
                    labels: "testing".to_string(),
                },
                IssueRow {
                    id: "PROJ-5".to_string(),
                    title: "Update documentation".to_string(),
                    status: "Open".to_string(),
                    priority: "Low".to_string(),
                    assignee: "unassigned".to_string(),
                    reporter: "bob@example.com".to_string(),
                    created_at: now.clone(),
                    updated_at: now.clone(),
                    labels: "documentation".to_string(),
                },
            ],
            epics: vec![
                EpicRow {
                    id: "EPIC-1".to_string(),
                    title: "Q1 Product Launch".to_string(),
                    status: "In Progress".to_string(),
                    progress: "65%".to_string(),
                    issues_count: "12".to_string(),
                    start_date: "2025-01-01".to_string(),
                    end_date: "2025-03-31".to_string(),
                },
                EpicRow {
                    id: "EPIC-2".to_string(),
                    title: "Mobile App Development".to_string(),
                    status: "Planning".to_string(),
                    progress: "15%".to_string(),
                    issues_count: "8".to_string(),
                    start_date: "2025-02-01".to_string(),
                    end_date: "2025-06-30".to_string(),
                },
                EpicRow {
                    id: "EPIC-3".to_string(),
                    title: "Infrastructure Upgrade".to_string(),
                    status: "Completed".to_string(),
                    progress: "100%".to_string(),
                    issues_count: "5".to_string(),
                    start_date: "2024-11-01".to_string(),
                    end_date: "2024-12-31".to_string(),
                },
            ],
            sprints: vec![
                SprintRow {
                    id: "SPRINT-1".to_string(),
                    name: "Sprint 2025-01".to_string(),
                    status: "Active".to_string(),
                    start_date: "2025-01-01".to_string(),
                    end_date: "2025-01-14".to_string(),
                    goal: "Complete authentication and user management".to_string(),
                    issues_count: "15".to_string(),
                    completed: "8".to_string(),
                },
                SprintRow {
                    id: "SPRINT-2".to_string(),
                    name: "Sprint 2024-26".to_string(),
                    status: "Completed".to_string(),
                    start_date: "2024-12-18".to_string(),
                    end_date: "2024-12-31".to_string(),
                    goal: "Bug fixes and performance improvements".to_string(),
                    issues_count: "12".to_string(),
                    completed: "12".to_string(),
                },
                SprintRow {
                    id: "SPRINT-3".to_string(),
                    name: "Sprint 2025-02".to_string(),
                    status: "Planning".to_string(),
                    start_date: "2025-01-15".to_string(),
                    end_date: "2025-01-28".to_string(),
                    goal: "Frontend redesign and new features".to_string(),
                    issues_count: "10".to_string(),
                    completed: "0".to_string(),
                },
            ],
            labels: vec![
                LabelRow {
                    id: "1".to_string(),
                    name: "backend".to_string(),
                    color: "#0052CC".to_string(),
                    description: "Backend development tasks".to_string(),
                    issues_count: "8".to_string(),
                },
                LabelRow {
                    id: "2".to_string(),
                    name: "frontend".to_string(),
                    color: "#36B37E".to_string(),
                    description: "Frontend development tasks".to_string(),
                    issues_count: "12".to_string(),
                },
                LabelRow {
                    id: "3".to_string(),
                    name: "bug".to_string(),
                    color: "#FF5630".to_string(),
                    description: "Bug reports".to_string(),
                    issues_count: "5".to_string(),
                },
                LabelRow {
                    id: "4".to_string(),
                    name: "security".to_string(),
                    color: "#FF991F".to_string(),
                    description: "Security-related issues".to_string(),
                    issues_count: "3".to_string(),
                },
                LabelRow {
                    id: "5".to_string(),
                    name: "documentation".to_string(),
                    color: "#6554C0".to_string(),
                    description: "Documentation updates".to_string(),
                    issues_count: "7".to_string(),
                },
            ],
            milestones: vec![
                MilestoneRow {
                    id: "M-1".to_string(),
                    title: "Version 1.0 Release".to_string(),
                    status: "Open".to_string(),
                    due_date: "2025-03-31".to_string(),
                    progress: "72%".to_string(),
                    issues_open: "8".to_string(),
                    issues_closed: "21".to_string(),
                },
                MilestoneRow {
                    id: "M-2".to_string(),
                    title: "Beta Launch".to_string(),
                    status: "Closed".to_string(),
                    due_date: "2024-12-15".to_string(),
                    progress: "100%".to_string(),
                    issues_open: "0".to_string(),
                    issues_closed: "15".to_string(),
                },
                MilestoneRow {
                    id: "M-3".to_string(),
                    title: "Version 2.0 Planning".to_string(),
                    status: "Open".to_string(),
                    due_date: "2025-06-30".to_string(),
                    progress: "15%".to_string(),
                    issues_open: "25".to_string(),
                    issues_closed: "3".to_string(),
                },
            ],
            comments: vec![
                CommentRow {
                    id: "C-1".to_string(),
                    issue_id: "PROJ-1".to_string(),
                    author: "alice@example.com".to_string(),
                    body: "I've started working on the OAuth2 integration.".to_string(),
                    created_at: now.clone(),
                },
                CommentRow {
                    id: "C-2".to_string(),
                    issue_id: "PROJ-1".to_string(),
                    author: "bob@example.com".to_string(),
                    body: "Great! Let me know if you need help with the JWT token handling.".to_string(),
                    created_at: now.clone(),
                },
                CommentRow {
                    id: "C-3".to_string(),
                    issue_id: "PROJ-2".to_string(),
                    author: "charlie@example.com".to_string(),
                    body: "I've attached the mockups in Figma.".to_string(),
                    created_at: now.clone(),
                },
                CommentRow {
                    id: "C-4".to_string(),
                    issue_id: "PROJ-3".to_string(),
                    author: "bob@example.com".to_string(),
                    body: "Fixed by updating the connection pool configuration.".to_string(),
                    created_at: now.clone(),
                },
            ],
        }
    }
}

impl Default for MockProjectsBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ProjectsBackend for MockProjectsBackend {
    async fn query_issues(&self) -> Result<Vec<IssueRow>> {
        Ok(self.issues.clone())
    }

    async fn query_epics(&self) -> Result<Vec<EpicRow>> {
        Ok(self.epics.clone())
    }

    async fn query_sprints(&self) -> Result<Vec<SprintRow>> {
        Ok(self.sprints.clone())
    }

    async fn query_labels(&self) -> Result<Vec<LabelRow>> {
        Ok(self.labels.clone())
    }

    async fn query_milestones(&self) -> Result<Vec<MilestoneRow>> {
        Ok(self.milestones.clone())
    }

    async fn query_comments(&self, issue_id: Option<&str>) -> Result<Vec<CommentRow>> {
        if let Some(id) = issue_id {
            Ok(self
                .comments
                .iter()
                .filter(|c| c.issue_id == id)
                .cloned()
                .collect())
        } else {
            Ok(self.comments.clone())
        }
    }

    async fn create_issue(&self, title: &str, _description: Option<&str>) -> Result<String> {
        let issue_id = format!("PROJ-{}", Uuid::new_v4().to_string().split('-').next().unwrap());
        Ok(format!("Created issue {} with title '{}'", issue_id, title))
    }

    async fn assign_issue(&self, issue_id: &str, assignee: &str) -> Result<()> {
        // In a real implementation, this would update the backend
        println!("Assigned issue {} to {}", issue_id, assignee);
        Ok(())
    }

    async fn transition_issue(&self, issue_id: &str, status: &str) -> Result<()> {
        // In a real implementation, this would update the backend
        println!("Transitioned issue {} to {}", issue_id, status);
        Ok(())
    }

    async fn close_issue(&self, issue_id: &str) -> Result<()> {
        // In a real implementation, this would update the backend
        println!("Closed issue {}", issue_id);
        Ok(())
    }

    async fn add_comment(&self, issue_id: &str, body: &str) -> Result<String> {
        let comment_id = format!("C-{}", Uuid::new_v4().to_string().split('-').next().unwrap());
        Ok(format!(
            "Added comment {} to issue {}: {}",
            comment_id, issue_id, body
        ))
    }
}
