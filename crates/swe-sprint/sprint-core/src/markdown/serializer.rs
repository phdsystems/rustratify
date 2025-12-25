//! Markdown serialization for sprint boards and backlogs.

use sprint_common::{Backlog, BacklogItem, Effort, Priority, SprintBoard, SprintError, TaskStatus};

/// Serializes a sprint board to markdown format.
///
/// The output follows the sprint board schema with proper formatting for:
/// - Sprint metadata (title, description, dates)
/// - Epics organized by sections
/// - Tasks with status indicators and metadata
pub async fn serialize_sprint_board(board: &SprintBoard) -> Result<String, SprintError> {
    let mut output = String::new();

    // Write title
    output.push_str(&format!("# {}\n\n", board.title));

    // Write description if present
    if let Some(desc) = &board.description {
        output.push_str(&format!("**Description:** {}\n\n", desc));
    }

    // Write dates if present
    if let Some(start) = &board.start_date {
        if let Some(end) = &board.end_date {
            output.push_str(&format!(
                "**Duration:** {} - {}\n\n",
                start.format("%Y-%m-%d"),
                end.format("%Y-%m-%d")
            ));
        }
    }

    // Write additional metadata
    for (key, value) in &board.metadata {
        output.push_str(&format!("**{}:** {}\n", key, value));
    }
    if !board.metadata.is_empty() {
        output.push('\n');
    }

    // Write epics
    for epic in &board.epics {
        output.push_str(&format!("## {}\n\n", epic.title));

        if let Some(desc) = &epic.description {
            output.push_str(&format!("{}\n\n", desc));
        }

        // Group tasks by status
        let mut todo_tasks = Vec::new();
        let mut in_progress_tasks = Vec::new();
        let mut in_review_tasks = Vec::new();
        let mut done_tasks = Vec::new();

        for task in &epic.tasks {
            match task.status {
                TaskStatus::Backlog | TaskStatus::ToDo => todo_tasks.push(task),
                TaskStatus::InProgress => in_progress_tasks.push(task),
                TaskStatus::InReview => in_review_tasks.push(task),
                TaskStatus::Done => done_tasks.push(task),
            }
        }

        // Write TODO section
        if !todo_tasks.is_empty() {
            output.push_str("### TODO\n\n");
            for task in todo_tasks {
                output.push_str(&serialize_task(task, false));
            }
            output.push('\n');
        }

        // Write IN PROGRESS section
        if !in_progress_tasks.is_empty() {
            output.push_str("### IN PROGRESS\n\n");
            for task in in_progress_tasks {
                output.push_str(&serialize_task(task, false));
            }
            output.push('\n');
        }

        // Write IN REVIEW section
        if !in_review_tasks.is_empty() {
            output.push_str("### IN REVIEW\n\n");
            for task in in_review_tasks {
                output.push_str(&serialize_task(task, false));
            }
            output.push('\n');
        }

        // Write DONE section
        if !done_tasks.is_empty() {
            output.push_str("### DONE\n\n");
            for task in done_tasks {
                output.push_str(&serialize_task(task, true));
            }
            output.push('\n');
        }
    }

    Ok(output)
}

/// Serializes a single task to markdown format.
fn serialize_task(task: &sprint_common::Task, is_done: bool) -> String {
    let checkbox = if is_done { "[x]" } else { "[ ]" };
    let priority = format_priority(&task.priority);
    let effort = format_effort(&task.effort);

    let mut metadata_parts = vec![
        format!("Priority: {}", priority),
        format!("Effort: {}", effort),
    ];

    if let Some(assignee) = &task.assignee {
        metadata_parts.push(format!("Assignee: {}", assignee));
    }

    let metadata = metadata_parts.join(", ");

    format!(
        "- {} **[{}]** {} ({})\n",
        checkbox, task.id, task.title, metadata
    )
}

/// Formats a priority enum to string.
fn format_priority(priority: &Priority) -> String {
    match priority {
        Priority::P0 => "P0".to_string(),
        Priority::P1 => "P1".to_string(),
        Priority::P2 => "P2".to_string(),
        Priority::P3 => "P3".to_string(),
    }
}

/// Formats an effort enum to string.
fn format_effort(effort: &Effort) -> String {
    match effort {
        Effort::S => "S".to_string(),
        Effort::M => "M".to_string(),
        Effort::L => "L".to_string(),
        Effort::XL => "XL".to_string(),
    }
}

/// Formats a task status to string.
fn format_status(status: &TaskStatus) -> String {
    match status {
        TaskStatus::Backlog => "Backlog".to_string(),
        TaskStatus::ToDo => "TODO".to_string(),
        TaskStatus::InProgress => "In Progress".to_string(),
        TaskStatus::InReview => "In Review".to_string(),
        TaskStatus::Done => "Done".to_string(),
    }
}

/// Serializes a backlog to markdown format.
///
/// The output follows the backlog schema with proper formatting for:
/// - Backlog title and metadata
/// - Items grouped by epic
/// - Item metadata (priority, effort, status)
pub async fn serialize_backlog(backlog: &Backlog) -> Result<String, SprintError> {
    let mut output = String::new();

    // Write title
    output.push_str("# Product Backlog\n\n");

    // Write metadata
    output.push_str(&format!(
        "**Last Updated:** {}\n\n",
        chrono::Utc::now().format("%Y-%m-%d")
    ));

    // Group items by epic
    let mut epic_groups: std::collections::HashMap<Option<String>, Vec<&BacklogItem>> =
        std::collections::HashMap::new();

    for item in backlog {
        epic_groups
            .entry(item.epic_id.clone())
            .or_default()
            .push(item);
    }

    // Write items without epic first
    if let Some(items) = epic_groups.get(&None) {
        output.push_str("## Prioritized Items\n\n");
        for item in items {
            output.push_str(&serialize_backlog_item(item));
        }
        output.push('\n');
    }

    // Write items grouped by epic
    let mut epic_ids: Vec<_> = epic_groups
        .keys()
        .filter(|k| k.is_some())
        .collect();
    epic_ids.sort();

    for epic_id in epic_ids {
        if let Some(items) = epic_groups.get(epic_id) {
            if let Some(epic_name) = epic_id {
                output.push_str(&format!("### Epic: {}\n\n", epic_name));
                for item in items {
                    output.push_str(&serialize_backlog_item(item));
                }
                output.push('\n');
            }
        }
    }

    Ok(output)
}

/// Serializes a single backlog item to markdown format.
pub fn serialize_backlog_item(item: &BacklogItem) -> String {
    let priority = format_priority(&item.priority);
    let effort = format_effort(&item.effort);
    let status = format_status(&item.status);

    let metadata = format!("Priority: {}, Effort: {}, Status: {}", priority, effort, status);

    format!(
        "- [ ] **[{}]** {} ({})\n",
        item.id, item.feature, metadata
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use sprint_common::{Epic, Task};

    #[tokio::test]
    async fn test_serialize_sprint_board() {
        let mut board = SprintBoard::new("Sprint 1: Test Sprint");
        board.description = Some("Test description".to_string());

        let mut epic = Epic::new("epic-1", "Test Epic");
        let mut task = Task::new("TASK-001", "Test task");
        task.status = TaskStatus::ToDo;
        task.priority = Priority::P0;
        task.effort = Effort::M;
        epic.add_task(task);

        board.add_epic(epic);

        let markdown = serialize_sprint_board(&board).await.unwrap();

        assert!(markdown.contains("# Sprint 1: Test Sprint"));
        assert!(markdown.contains("**Description:** Test description"));
        assert!(markdown.contains("## Test Epic"));
        assert!(markdown.contains("### TODO"));
        assert!(markdown.contains("- [ ] **[TASK-001]** Test task (Priority: P0, Effort: M)"));
    }

    #[tokio::test]
    async fn test_serialize_backlog() {
        let item1 = BacklogItem::new("STORY-001", "First story")
            .with_priority(Priority::P0)
            .with_effort(Effort::L);

        let item2 = BacklogItem::new("STORY-002", "Second story")
            .with_priority(Priority::P1)
            .with_effort(Effort::M)
            .with_epic("user-management");

        let backlog = vec![item1, item2];
        let markdown = serialize_backlog(&backlog).await.unwrap();

        assert!(markdown.contains("# Product Backlog"));
        assert!(markdown.contains("- [ ] **[STORY-001]** First story"));
        assert!(markdown.contains("- [ ] **[STORY-002]** Second story"));
    }
}
