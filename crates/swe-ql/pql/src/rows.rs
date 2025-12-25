//! Row types for PQL query results

use serde::{Deserialize, Serialize};

/// Issue row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueRow {
    pub id: String,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub assignee: String,
    pub reporter: String,
    pub created_at: String,
    pub updated_at: String,
    pub labels: String,
}

impl IssueRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "title",
            "status",
            "priority",
            "assignee",
            "reporter",
            "created_at",
            "updated_at",
            "labels",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "title" => Some(self.title.clone()),
            "status" => Some(self.status.clone()),
            "priority" => Some(self.priority.clone()),
            "assignee" => Some(self.assignee.clone()),
            "reporter" => Some(self.reporter.clone()),
            "created_at" => Some(self.created_at.clone()),
            "updated_at" => Some(self.updated_at.clone()),
            "labels" => Some(self.labels.clone()),
            _ => None,
        }
    }
}

/// Epic row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpicRow {
    pub id: String,
    pub title: String,
    pub status: String,
    pub progress: String,
    pub issues_count: String,
    pub start_date: String,
    pub end_date: String,
}

impl EpicRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "title",
            "status",
            "progress",
            "issues_count",
            "start_date",
            "end_date",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "title" => Some(self.title.clone()),
            "status" => Some(self.status.clone()),
            "progress" => Some(self.progress.clone()),
            "issues_count" => Some(self.issues_count.clone()),
            "start_date" => Some(self.start_date.clone()),
            "end_date" => Some(self.end_date.clone()),
            _ => None,
        }
    }
}

/// Sprint row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SprintRow {
    pub id: String,
    pub name: String,
    pub status: String,
    pub start_date: String,
    pub end_date: String,
    pub goal: String,
    pub issues_count: String,
    pub completed: String,
}

impl SprintRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "name",
            "status",
            "start_date",
            "end_date",
            "goal",
            "issues_count",
            "completed",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "status" => Some(self.status.clone()),
            "start_date" => Some(self.start_date.clone()),
            "end_date" => Some(self.end_date.clone()),
            "goal" => Some(self.goal.clone()),
            "issues_count" => Some(self.issues_count.clone()),
            "completed" => Some(self.completed.clone()),
            _ => None,
        }
    }
}

/// Label row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabelRow {
    pub id: String,
    pub name: String,
    pub color: String,
    pub description: String,
    pub issues_count: String,
}

impl LabelRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "name", "color", "description", "issues_count"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "color" => Some(self.color.clone()),
            "description" => Some(self.description.clone()),
            "issues_count" => Some(self.issues_count.clone()),
            _ => None,
        }
    }
}

/// Milestone row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MilestoneRow {
    pub id: String,
    pub title: String,
    pub status: String,
    pub due_date: String,
    pub progress: String,
    pub issues_open: String,
    pub issues_closed: String,
}

impl MilestoneRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "id",
            "title",
            "status",
            "due_date",
            "progress",
            "issues_open",
            "issues_closed",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "title" => Some(self.title.clone()),
            "status" => Some(self.status.clone()),
            "due_date" => Some(self.due_date.clone()),
            "progress" => Some(self.progress.clone()),
            "issues_open" => Some(self.issues_open.clone()),
            "issues_closed" => Some(self.issues_closed.clone()),
            _ => None,
        }
    }
}

/// Comment row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentRow {
    pub id: String,
    pub issue_id: String,
    pub author: String,
    pub body: String,
    pub created_at: String,
}

impl CommentRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "issue_id", "author", "body", "created_at"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "issue_id" => Some(self.issue_id.clone()),
            "author" => Some(self.author.clone()),
            "body" => Some(self.body.clone()),
            "created_at" => Some(self.created_at.clone()),
            _ => None,
        }
    }
}

/// Generic row enum for query results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PqlRow {
    Issue(IssueRow),
    Epic(EpicRow),
    Sprint(SprintRow),
    Label(LabelRow),
    Milestone(MilestoneRow),
    Comment(CommentRow),
}

impl PqlRow {
    pub fn get(&self, column: &str) -> Option<String> {
        match self {
            PqlRow::Issue(r) => r.get(column),
            PqlRow::Epic(r) => r.get(column),
            PqlRow::Sprint(r) => r.get(column),
            PqlRow::Label(r) => r.get(column),
            PqlRow::Milestone(r) => r.get(column),
            PqlRow::Comment(r) => r.get(column),
        }
    }
}
