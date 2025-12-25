//! Markdown parsing implementation for sprint boards and backlogs.

use async_trait::async_trait;
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag};
use regex::Regex;
use sprint_common::{
    Backlog, BacklogItem, Epic, Effort, Priority, SprintBoard, SprintError, Task, TaskStatus,
};
use sprint_spi::MarkdownParser;
use std::sync::OnceLock;

/// Parser for sprint board markdown files.
///
/// This implementation parses markdown files following the sprint board schema:
/// - Sprint metadata (title, dates, description)
/// - Epic sections with tasks
/// - Task metadata (status, priority, effort, assignee)
pub struct SprintMarkdownParser;

impl SprintMarkdownParser {
    /// Creates a new sprint markdown parser.
    pub fn new() -> Self {
        Self
    }

    /// Parses metadata from a markdown line.
    ///
    /// Expected format: `**Key:** Value`
    fn parse_metadata(&self, line: &str) -> Option<(String, String)> {
        static METADATA_REGEX: OnceLock<Regex> = OnceLock::new();
        let re = METADATA_REGEX.get_or_init(|| {
            Regex::new(r"^\*\*([^:]+):\*\*\s*(.+)$").unwrap()
        });

        re.captures(line).map(|caps| {
            (caps[1].trim().to_string(), caps[2].trim().to_string())
        })
    }

    /// Parses task metadata from a task line.
    ///
    /// Expected format: `- [ ] **[TASK-ID]** Title (Priority: P0, Effort: M, Assignee: user)`
    fn parse_task_metadata(&self, text: &str) -> TaskMetadata {
        static TASK_REGEX: OnceLock<Regex> = OnceLock::new();
        let re = TASK_REGEX.get_or_init(|| {
            Regex::new(r"\*\*\[([^\]]+)\]\*\*\s+([^(]+)(?:\(([^)]+)\))?").unwrap()
        });

        let mut metadata = TaskMetadata::default();

        if let Some(caps) = re.captures(text) {
            metadata.id = caps.get(1).map(|m| m.as_str().to_string());
            metadata.title = caps.get(2).map(|m| m.as_str().trim().to_string());

            if let Some(meta_str) = caps.get(3) {
                let meta_text = meta_str.as_str();
                metadata.priority = Self::parse_priority(meta_text);
                metadata.effort = Self::parse_effort(meta_text);
                metadata.assignee = Self::parse_assignee(meta_text);
            }
        }

        metadata
    }

    /// Parses priority from metadata string.
    fn parse_priority(text: &str) -> Option<Priority> {
        static PRIORITY_REGEX: OnceLock<Regex> = OnceLock::new();
        let re = PRIORITY_REGEX.get_or_init(|| {
            Regex::new(r"Priority:\s*P([0-3])").unwrap()
        });

        re.captures(text).and_then(|caps| {
            match caps.get(1).map(|m| m.as_str()) {
                Some("0") => Some(Priority::P0),
                Some("1") => Some(Priority::P1),
                Some("2") => Some(Priority::P2),
                Some("3") => Some(Priority::P3),
                _ => None,
            }
        })
    }

    /// Parses effort from metadata string.
    fn parse_effort(text: &str) -> Option<Effort> {
        static EFFORT_REGEX: OnceLock<Regex> = OnceLock::new();
        let re = EFFORT_REGEX.get_or_init(|| {
            Regex::new(r"Effort:\s*(S|M|L|XL)").unwrap()
        });

        re.captures(text).and_then(|caps| {
            match caps.get(1).map(|m| m.as_str()) {
                Some("S") => Some(Effort::S),
                Some("M") => Some(Effort::M),
                Some("L") => Some(Effort::L),
                Some("XL") => Some(Effort::XL),
                _ => None,
            }
        })
    }

    /// Parses assignee from metadata string.
    fn parse_assignee(text: &str) -> Option<String> {
        static ASSIGNEE_REGEX: OnceLock<Regex> = OnceLock::new();
        let re = ASSIGNEE_REGEX.get_or_init(|| {
            Regex::new(r"Assignee:\s*([^,)]+)").unwrap()
        });

        re.captures(text).map(|caps| caps[1].trim().to_string())
    }

    /// Determines task status from markdown list item format.
    fn parse_task_status(&self, is_checked: bool, current_section: &str) -> TaskStatus {
        if is_checked {
            return TaskStatus::Done;
        }

        match current_section.to_lowercase().as_str() {
            "todo" | "to do" => TaskStatus::ToDo,
            "in progress" | "in-progress" | "wip" => TaskStatus::InProgress,
            "in review" | "review" => TaskStatus::InReview,
            "done" | "completed" => TaskStatus::Done,
            _ => TaskStatus::Backlog,
        }
    }
}

impl Default for SprintMarkdownParser {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl MarkdownParser for SprintMarkdownParser {
    async fn parse_sprint_board(&self, markdown: &str) -> Result<SprintBoard, SprintError> {
        let parser = Parser::new(markdown);

        let mut board = SprintBoard::new("Untitled Sprint");
        let mut current_epic: Option<Epic> = None;
        let mut current_section = String::new();
        let mut current_text = String::new();
        let mut in_list = false;
        let mut task_checked = false;

        let mut current_heading_level: Option<HeadingLevel> = None;

        for event in parser {
            match event {
                Event::Start(Tag::Heading(level, _, _)) => {
                    current_heading_level = Some(level);
                    current_text.clear();
                }
                Event::End(Tag::Heading(..)) => {
                    match current_heading_level {
                        Some(HeadingLevel::H1) => {
                            board.title = current_text.trim().to_string();
                        }
                        Some(HeadingLevel::H2) => {
                            // Save previous epic if exists
                            if let Some(epic) = current_epic.take() {
                                board.add_epic(epic);
                            }
                            let heading = current_text.trim();
                            // Check if this is an epic heading (starts with "Epic:")
                            if heading.to_lowercase().starts_with("epic:") {
                                let epic_title = heading[5..].trim().to_string();
                                let epic_id = epic_title
                                    .to_lowercase()
                                    .replace(' ', "-")
                                    .chars()
                                    .filter(|c| c.is_alphanumeric() || *c == '-')
                                    .collect::<String>();
                                current_epic = Some(Epic::new(epic_id, epic_title));
                            } else {
                                // Regular H2 heading, could be a section or standalone epic
                                let epic_title = heading.to_string();
                                let epic_id = epic_title
                                    .to_lowercase()
                                    .replace(' ', "-")
                                    .chars()
                                    .filter(|c| c.is_alphanumeric() || *c == '-')
                                    .collect::<String>();
                                current_epic = Some(Epic::new(epic_id, epic_title));
                            }
                        }
                        Some(HeadingLevel::H3) => {
                            current_section = current_text.trim().to_string();
                        }
                        _ => {}
                    }
                    current_text.clear();
                    current_heading_level = None;
                }
                Event::Start(Tag::List(_)) => {
                    in_list = true;
                }
                Event::End(Tag::List(_)) => {
                    in_list = false;
                }
                Event::Start(Tag::Item) => {
                    current_text.clear();
                    task_checked = false;
                }
                Event::End(Tag::Item) => {
                    if in_list && !current_text.is_empty() {
                        let metadata = self.parse_task_metadata(&current_text);

                        if let (Some(id), Some(title)) = (metadata.id, metadata.title) {
                            let mut task = Task::new(id, title);
                            task.status = self.parse_task_status(task_checked, &current_section);
                            task.priority = metadata.priority.unwrap_or_default();
                            task.effort = metadata.effort.unwrap_or_default();

                            if let Some(assignee) = metadata.assignee {
                                task.assign_to(assignee);
                            }

                            if let Some(epic) = current_epic.as_mut() {
                                epic.add_task(task);
                            }
                        }
                    }
                    current_text.clear();
                }
                Event::TaskListMarker(checked) => {
                    task_checked = checked;
                }
                Event::Text(text) => {
                    current_text.push_str(&text);
                }
                Event::Code(code) => {
                    current_text.push_str(&code);
                }
                Event::Start(Tag::Strong) | Event::End(Tag::Strong) => {
                    current_text.push_str("**");
                }
                Event::Start(Tag::Paragraph) => {
                    if !in_list {
                        current_text.clear();
                    }
                }
                Event::End(Tag::Paragraph) => {
                    if !in_list && !current_text.is_empty() {
                        // Parse metadata lines
                        if let Some((key, value)) = self.parse_metadata(&current_text) {
                            match key.as_str() {
                                "Description" => board.description = Some(value),
                                _ => {
                                    board.set_metadata(key, value);
                                }
                            }
                        }
                        current_text.clear();
                    }
                }
                _ => {}
            }
        }

        // Add the last epic if exists
        if let Some(epic) = current_epic {
            board.add_epic(epic);
        }

        Ok(board)
    }

    async fn serialize_sprint_board(&self, board: &SprintBoard) -> Result<String, SprintError> {
        crate::markdown::serializer::serialize_sprint_board(board).await
    }

    async fn parse_backlog(&self, markdown: &str) -> Result<Backlog, SprintError> {
        let parser = BacklogMarkdownParser::new();
        parser.parse_backlog_internal(markdown).await
    }

    async fn serialize_backlog(&self, backlog: &Backlog) -> Result<String, SprintError> {
        crate::markdown::serializer::serialize_backlog(backlog).await
    }
}

/// Parser for backlog markdown files.
pub struct BacklogMarkdownParser;

impl BacklogMarkdownParser {
    /// Creates a new backlog markdown parser.
    pub fn new() -> Self {
        Self
    }

    /// Internal implementation for parsing backlog items.
    async fn parse_backlog_internal(&self, markdown: &str) -> Result<Backlog, SprintError> {
        let parser = Parser::new(markdown);

        let mut items = Vec::new();
        let mut current_epic_id: Option<String> = None;
        let mut current_text = String::new();
        let mut in_list = false;
        let mut _current_section = String::new();
        let mut current_heading_level: Option<HeadingLevel> = None;

        for event in parser {
            match event {
                Event::Start(Tag::Heading(level, _, _)) => {
                    current_heading_level = Some(level);
                    current_text.clear();
                }
                Event::End(Tag::Heading(..)) => {
                    match current_heading_level {
                        Some(HeadingLevel::H2) => {
                            _current_section = current_text.trim().to_string();
                        }
                        Some(HeadingLevel::H3) => {
                            let heading = current_text.trim();
                            // Check if this is an epic heading
                            if heading.to_lowercase().starts_with("epic:") {
                                let epic_title = heading[5..].trim();
                                current_epic_id = Some(
                                    epic_title
                                        .to_lowercase()
                                        .replace(' ', "-")
                                        .chars()
                                        .filter(|c| c.is_alphanumeric() || *c == '-')
                                        .collect::<String>()
                                );
                            }
                        }
                        _ => {}
                    }
                    current_text.clear();
                    current_heading_level = None;
                }
                Event::Start(Tag::List(_)) => {
                    in_list = true;
                }
                Event::End(Tag::List(_)) => {
                    in_list = false;
                }
                Event::Start(Tag::Item) => {
                    current_text.clear();
                }
                Event::End(Tag::Item) => {
                    if in_list && !current_text.is_empty() {
                        let metadata = Self::parse_backlog_item_metadata(&current_text);

                        if let (Some(id), Some(feature)) = (metadata.id, metadata.title) {
                            let mut item = BacklogItem::new(id, feature);
                            item.priority = metadata.priority.unwrap_or_default();
                            item.effort = metadata.effort.unwrap_or_default();
                            item.status = metadata.status.unwrap_or(TaskStatus::Backlog);

                            if let Some(epic_id) = current_epic_id.as_ref() {
                                item.epic_id = Some(epic_id.clone());
                            }

                            items.push(item);
                        }
                    }
                    current_text.clear();
                }
                Event::Text(text) => {
                    current_text.push_str(&text);
                }
                Event::Code(code) => {
                    current_text.push_str(&code);
                }
                Event::Start(Tag::Strong) | Event::End(Tag::Strong) => {
                    current_text.push_str("**");
                }
                _ => {}
            }
        }

        Ok(items)
    }

    /// Parses backlog item metadata from a list item.
    fn parse_backlog_item_metadata(text: &str) -> TaskMetadata {
        static ITEM_REGEX: OnceLock<Regex> = OnceLock::new();
        let re = ITEM_REGEX.get_or_init(|| {
            Regex::new(r"\*\*\[([^\]]+)\]\*\*\s+([^(]+)(?:\(([^)]+)\))?").unwrap()
        });

        let mut metadata = TaskMetadata::default();

        if let Some(caps) = re.captures(text) {
            metadata.id = caps.get(1).map(|m| m.as_str().to_string());
            metadata.title = caps.get(2).map(|m| m.as_str().trim().to_string());

            if let Some(meta_str) = caps.get(3) {
                let meta_text = meta_str.as_str();
                metadata.priority = SprintMarkdownParser::parse_priority(meta_text);
                metadata.effort = SprintMarkdownParser::parse_effort(meta_text);
                metadata.status = Self::parse_status(meta_text);
            }
        }

        metadata
    }

    /// Parses status from metadata string.
    fn parse_status(text: &str) -> Option<TaskStatus> {
        static STATUS_REGEX: OnceLock<Regex> = OnceLock::new();
        let re = STATUS_REGEX.get_or_init(|| {
            Regex::new(r"Status:\s*([^,)]+)").unwrap()
        });

        re.captures(text).and_then(|caps| {
            match caps.get(1).map(|m| m.as_str().trim().to_lowercase()).as_deref() {
                Some("backlog") => Some(TaskStatus::Backlog),
                Some("todo") | Some("to do") => Some(TaskStatus::ToDo),
                Some("in progress") | Some("in-progress") => Some(TaskStatus::InProgress),
                Some("in review") | Some("review") => Some(TaskStatus::InReview),
                Some("done") | Some("completed") => Some(TaskStatus::Done),
                _ => None,
            }
        })
    }
}

impl Default for BacklogMarkdownParser {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl MarkdownParser for BacklogMarkdownParser {
    async fn parse_sprint_board(&self, _markdown: &str) -> Result<SprintBoard, SprintError> {
        Err(SprintError::ParseError(
            "BacklogMarkdownParser cannot parse sprint boards".to_string()
        ))
    }

    async fn serialize_sprint_board(&self, _board: &SprintBoard) -> Result<String, SprintError> {
        Err(SprintError::ParseError(
            "BacklogMarkdownParser cannot serialize sprint boards".to_string()
        ))
    }

    async fn parse_backlog(&self, markdown: &str) -> Result<Backlog, SprintError> {
        self.parse_backlog_internal(markdown).await
    }

    async fn serialize_backlog(&self, backlog: &Backlog) -> Result<String, SprintError> {
        crate::markdown::serializer::serialize_backlog(backlog).await
    }
}

/// Temporary structure for holding parsed task metadata.
#[derive(Debug, Default)]
struct TaskMetadata {
    id: Option<String>,
    title: Option<String>,
    priority: Option<Priority>,
    effort: Option<Effort>,
    assignee: Option<String>,
    status: Option<TaskStatus>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_parse_simple_sprint_board() {
        let markdown = r#"# Sprint 1: Initial Setup

**Description:** Set up the project infrastructure

## Epic: Infrastructure

### TODO
- [ ] **[TASK-001]** Setup CI/CD (Priority: P0, Effort: M)
- [ ] **[TASK-002]** Configure linting (Priority: P1, Effort: S)

### DONE
- [x] **[TASK-003]** Create repository (Priority: P0, Effort: S)
"#;

        let parser = SprintMarkdownParser::new();
        let board = parser.parse_sprint_board(markdown).await.unwrap();

        assert_eq!(board.title, "Sprint 1: Initial Setup");
        assert_eq!(board.epics.len(), 1);

        let epic = &board.epics[0];
        assert_eq!(epic.title, "Infrastructure");
        assert_eq!(epic.tasks.len(), 3);
    }

    #[tokio::test]
    async fn test_parse_backlog() {
        let markdown = r#"# Product Backlog

## Prioritized Items

### Epic: User Management
- [ ] **[STORY-001]** User registration (Priority: P0, Effort: L, Status: Ready)
- [ ] **[STORY-002]** User login (Priority: P0, Effort: M, Status: Ready)
"#;

        let parser = BacklogMarkdownParser::new();
        let items = parser.parse_backlog(markdown).await.unwrap();

        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id, "STORY-001");
        assert_eq!(items[0].feature, "User registration");
        assert_eq!(items[0].priority, Priority::P0);
        assert_eq!(items[0].effort, Effort::L);
    }
}
