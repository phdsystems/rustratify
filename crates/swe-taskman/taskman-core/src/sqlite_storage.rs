//! SQLite storage implementation for tasks
//!
//! This provides a persistent storage backend using SQLite with rusqlite.
//! Supports all CRUD operations, filtering, sorting, and transaction safety.

use async_trait::async_trait;
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use std::any::Any;
use std::path::Path;
use std::sync::Arc;
use taskman_common::*;
use taskman_spi::TaskStorageProvider;
use tokio::sync::Mutex;

/// SQLite storage implementation
#[derive(Debug)]
pub struct SqliteStorage {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteStorage {
    /// Create a new SQLite storage with the given database path
    pub fn new<P: AsRef<Path>>(db_path: P) -> TaskResult<Self> {
        let mut conn = Connection::open(db_path).map_err(|e| {
            TaskError::StorageError(format!("Failed to open database: {}", e))
        })?;

        // Initialize schema immediately
        Self::init_schema(&mut conn)?;

        let storage = Self {
            conn: Arc::new(Mutex::new(conn)),
        };

        Ok(storage)
    }

    /// Create an in-memory SQLite storage (for testing)
    pub fn new_in_memory() -> TaskResult<Self> {
        let mut conn = Connection::open_in_memory().map_err(|e| {
            TaskError::StorageError(format!("Failed to open in-memory database: {}", e))
        })?;

        // Initialize schema immediately
        Self::init_schema(&mut conn)?;

        let storage = Self {
            conn: Arc::new(Mutex::new(conn)),
        };

        Ok(storage)
    }

    /// Initialize database schema
    fn init_schema(conn: &mut Connection) -> TaskResult<()> {

        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS schema_version (
                version INTEGER PRIMARY KEY
            );

            CREATE TABLE IF NOT EXISTS tasks (
                id TEXT PRIMARY KEY,
                category TEXT NOT NULL,
                task_type TEXT,
                title TEXT NOT NULL,
                description TEXT,
                status TEXT NOT NULL,
                priority INTEGER NOT NULL,
                tags TEXT,
                assignee_id TEXT,
                assignee_name TEXT,
                assignee_initials TEXT,
                assignee_avatar TEXT,
                created_by TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                started_at TEXT,
                completed_at TEXT,
                due_date TEXT,
                estimated_duration INTEGER,
                queue_position INTEGER,
                run_id INTEGER,
                exit_code INTEGER,
                column_id TEXT,
                story_points INTEGER,
                milestone TEXT,
                progress INTEGER,
                metadata TEXT
            );

            CREATE TABLE IF NOT EXISTS task_schedules (
                task_id TEXT PRIMARY KEY,
                schedule_type TEXT NOT NULL,
                cron TEXT,
                run_at TEXT,
                timezone TEXT,
                next_run TEXT,
                last_run TEXT,
                enabled INTEGER NOT NULL,
                FOREIGN KEY(task_id) REFERENCES tasks(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS task_dependencies (
                task_id TEXT NOT NULL,
                dependency_id TEXT NOT NULL,
                dependency_type TEXT NOT NULL,
                condition TEXT NOT NULL,
                PRIMARY KEY(task_id, dependency_id),
                FOREIGN KEY(task_id) REFERENCES tasks(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS task_execution (
                task_id TEXT PRIMARY KEY,
                command TEXT NOT NULL,
                args TEXT,
                cwd TEXT,
                env TEXT,
                timeout INTEGER,
                retries INTEGER,
                retry_delay INTEGER,
                FOREIGN KEY(task_id) REFERENCES tasks(id) ON DELETE CASCADE
            );

            CREATE INDEX IF NOT EXISTS idx_tasks_category ON tasks(category);
            CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks(status);
            CREATE INDEX IF NOT EXISTS idx_tasks_priority ON tasks(priority);
            CREATE INDEX IF NOT EXISTS idx_tasks_created_at ON tasks(created_at);
            CREATE INDEX IF NOT EXISTS idx_tasks_updated_at ON tasks(updated_at);
            CREATE INDEX IF NOT EXISTS idx_tasks_due_date ON tasks(due_date);
            CREATE INDEX IF NOT EXISTS idx_tasks_column_id ON tasks(column_id);
            CREATE INDEX IF NOT EXISTS idx_tasks_queue_position ON tasks(queue_position);

            INSERT OR IGNORE INTO schema_version (version) VALUES (1);
            "#,
        )
        .map_err(|e| TaskError::StorageError(format!("Failed to initialize schema: {}", e)))?;

        Ok(())
    }

    /// Save a task within a transaction
    fn save_task_tx(tx: &Transaction, task: &Task) -> TaskResult<()> {
        // Serialize complex fields
        let tags_json = task
            .tags
            .as_ref()
            .map(|t| serde_json::to_string(t).ok())
            .flatten();

        let metadata_json = task
            .metadata
            .as_ref()
            .map(|m| serde_json::to_string(m).ok())
            .flatten();

        // Insert or replace main task record
        tx.execute(
            r#"
            INSERT OR REPLACE INTO tasks (
                id, category, task_type, title, description, status, priority,
                tags, assignee_id, assignee_name, assignee_initials, assignee_avatar,
                created_by, created_at, updated_at, started_at, completed_at, due_date,
                estimated_duration, queue_position, run_id, exit_code, column_id,
                story_points, milestone, progress, metadata
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15,
                ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27
            )
            "#,
            params![
                task.id,
                serde_json::to_string(&task.category).unwrap(),
                task.task_type
                    .as_ref()
                    .map(|t| serde_json::to_string(t).unwrap()),
                task.title,
                task.description,
                serde_json::to_string(&task.status).unwrap(),
                task.priority as i32,
                tags_json,
                task.assignee.as_ref().map(|a| &a.id),
                task.assignee.as_ref().map(|a| &a.name),
                task.assignee.as_ref().map(|a| &a.initials),
                task.assignee.as_ref().and_then(|a| a.avatar.as_ref()),
                task.created_by,
                task.created_at.to_rfc3339(),
                task.updated_at.to_rfc3339(),
                task.started_at.as_ref().map(|d| d.to_rfc3339()),
                task.completed_at.as_ref().map(|d| d.to_rfc3339()),
                task.due_date.as_ref().map(|d| d.to_rfc3339()),
                task.estimated_duration,
                task.queue_position,
                task.run_id,
                task.exit_code,
                task.column_id,
                task.story_points,
                task.milestone,
                task.progress,
                metadata_json,
            ],
        )
        .map_err(|e| TaskError::StorageError(format!("Failed to save task: {}", e)))?;

        // Save schedule if present
        if let Some(ref schedule) = task.schedule {
            tx.execute(
                r#"
                INSERT OR REPLACE INTO task_schedules (
                    task_id, schedule_type, cron, run_at, timezone, next_run, last_run, enabled
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                "#,
                params![
                    task.id,
                    serde_json::to_string(&schedule.schedule_type).unwrap(),
                    schedule.cron,
                    schedule.run_at.as_ref().map(|d| d.to_rfc3339()),
                    schedule.timezone,
                    schedule.next_run.as_ref().map(|d| d.to_rfc3339()),
                    schedule.last_run.as_ref().map(|d| d.to_rfc3339()),
                    schedule.enabled as i32,
                ],
            )
            .map_err(|e| TaskError::StorageError(format!("Failed to save schedule: {}", e)))?;
        } else {
            // Remove schedule if not present
            tx.execute("DELETE FROM task_schedules WHERE task_id = ?1", params![task.id])
                .map_err(|e| {
                    TaskError::StorageError(format!("Failed to delete schedule: {}", e))
                })?;
        }

        // Save dependencies
        tx.execute(
            "DELETE FROM task_dependencies WHERE task_id = ?1",
            params![task.id],
        )
        .map_err(|e| TaskError::StorageError(format!("Failed to delete dependencies: {}", e)))?;

        if let Some(ref deps) = task.dependencies {
            for dep in deps {
                tx.execute(
                    r#"
                    INSERT INTO task_dependencies (task_id, dependency_id, dependency_type, condition)
                    VALUES (?1, ?2, ?3, ?4)
                    "#,
                    params![
                        task.id,
                        dep.task_id,
                        serde_json::to_string(&dep.dependency_type).unwrap(),
                        serde_json::to_string(&dep.condition).unwrap(),
                    ],
                )
                .map_err(|e| {
                    TaskError::StorageError(format!("Failed to save dependency: {}", e))
                })?;
            }
        }

        // Save execution config
        if let Some(ref exec) = task.execution {
            let args_json = exec
                .args
                .as_ref()
                .map(|a| serde_json::to_string(a).ok())
                .flatten();
            let env_json = exec
                .env
                .as_ref()
                .map(|e| serde_json::to_string(e).ok())
                .flatten();

            tx.execute(
                r#"
                INSERT OR REPLACE INTO task_execution (
                    task_id, command, args, cwd, env, timeout, retries, retry_delay
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                "#,
                params![
                    task.id,
                    exec.command,
                    args_json,
                    exec.cwd,
                    env_json,
                    exec.timeout.map(|t| t as i64),
                    exec.retries,
                    exec.retry_delay.map(|d| d as i64),
                ],
            )
            .map_err(|e| {
                TaskError::StorageError(format!("Failed to save execution config: {}", e))
            })?;
        } else {
            tx.execute("DELETE FROM task_execution WHERE task_id = ?1", params![task.id])
                .map_err(|e| {
                    TaskError::StorageError(format!("Failed to delete execution config: {}", e))
                })?;
        }

        Ok(())
    }

    /// Load a task from the database
    fn load_task(conn: &Connection, id: &str) -> TaskResult<Option<Task>> {
        let task_row = conn
            .query_row(
                r#"
                SELECT id, category, task_type, title, description, status, priority,
                       tags, assignee_id, assignee_name, assignee_initials, assignee_avatar,
                       created_by, created_at, updated_at, started_at, completed_at, due_date,
                       estimated_duration, queue_position, run_id, exit_code, column_id,
                       story_points, milestone, progress, metadata
                FROM tasks WHERE id = ?1
                "#,
                params![id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, Option<String>>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, i32>(6)?,
                        row.get::<_, Option<String>>(7)?,
                        row.get::<_, Option<String>>(8)?,
                        row.get::<_, Option<String>>(9)?,
                        row.get::<_, Option<String>>(10)?,
                        row.get::<_, Option<String>>(11)?,
                        row.get::<_, Option<String>>(12)?,
                        row.get::<_, String>(13)?,
                        row.get::<_, String>(14)?,
                        row.get::<_, Option<String>>(15)?,
                        row.get::<_, Option<String>>(16)?,
                        row.get::<_, Option<String>>(17)?,
                        row.get::<_, Option<u32>>(18)?,
                        row.get::<_, Option<i32>>(19)?,
                        row.get::<_, Option<u32>>(20)?,
                        row.get::<_, Option<i32>>(21)?,
                        row.get::<_, Option<String>>(22)?,
                        row.get::<_, Option<u32>>(23)?,
                        row.get::<_, Option<String>>(24)?,
                        row.get::<_, Option<u8>>(25)?,
                        row.get::<_, Option<String>>(26)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| TaskError::StorageError(format!("Failed to load task: {}", e)))?;

        let Some((
            id,
            category_str,
            task_type_str,
            title,
            description,
            status_str,
            priority_int,
            tags_json,
            assignee_id,
            assignee_name,
            assignee_initials,
            assignee_avatar,
            created_by,
            created_at_str,
            updated_at_str,
            started_at_str,
            completed_at_str,
            due_date_str,
            estimated_duration,
            queue_position,
            run_id,
            exit_code,
            column_id,
            story_points,
            milestone,
            progress,
            metadata_json,
        )) = task_row
        else {
            return Ok(None);
        };

        // Parse complex fields
        let category: TaskCategory = serde_json::from_str(&category_str)
            .map_err(|e| TaskError::SerializationError(format!("Invalid category: {}", e)))?;

        let task_type: Option<ExecutionTaskType> = task_type_str
            .as_ref()
            .map(|s| serde_json::from_str(s))
            .transpose()
            .map_err(|e| TaskError::SerializationError(format!("Invalid task_type: {}", e)))?;

        let status: TaskStatus = serde_json::from_str(&status_str)
            .map_err(|e| TaskError::SerializationError(format!("Invalid status: {}", e)))?;

        let priority = match priority_int {
            0 => TaskPriority::Low,
            1 => TaskPriority::Medium,
            2 => TaskPriority::High,
            3 => TaskPriority::Urgent,
            4 => TaskPriority::Critical,
            _ => TaskPriority::Medium,
        };

        let tags: Option<Vec<String>> = tags_json
            .as_ref()
            .map(|s| serde_json::from_str(s))
            .transpose()
            .map_err(|e| TaskError::SerializationError(format!("Invalid tags: {}", e)))?;

        let assignee = if let (Some(id), Some(name), Some(initials)) =
            (assignee_id, assignee_name, assignee_initials)
        {
            Some(TaskAssignee {
                id,
                name,
                initials,
                avatar: assignee_avatar,
            })
        } else {
            None
        };

        let created_at = chrono::DateTime::parse_from_rfc3339(&created_at_str)
            .map_err(|e| TaskError::SerializationError(format!("Invalid created_at: {}", e)))?
            .with_timezone(&chrono::Utc);

        let updated_at = chrono::DateTime::parse_from_rfc3339(&updated_at_str)
            .map_err(|e| TaskError::SerializationError(format!("Invalid updated_at: {}", e)))?
            .with_timezone(&chrono::Utc);

        let started_at = started_at_str
            .as_ref()
            .map(|s| chrono::DateTime::parse_from_rfc3339(s))
            .transpose()
            .map_err(|e| TaskError::SerializationError(format!("Invalid started_at: {}", e)))?
            .map(|dt| dt.with_timezone(&chrono::Utc));

        let completed_at = completed_at_str
            .as_ref()
            .map(|s| chrono::DateTime::parse_from_rfc3339(s))
            .transpose()
            .map_err(|e| TaskError::SerializationError(format!("Invalid completed_at: {}", e)))?
            .map(|dt| dt.with_timezone(&chrono::Utc));

        let due_date = due_date_str
            .as_ref()
            .map(|s| chrono::DateTime::parse_from_rfc3339(s))
            .transpose()
            .map_err(|e| TaskError::SerializationError(format!("Invalid due_date: {}", e)))?
            .map(|dt| dt.with_timezone(&chrono::Utc));

        let metadata = metadata_json
            .as_ref()
            .map(|s| serde_json::from_str(s))
            .transpose()
            .map_err(|e| TaskError::SerializationError(format!("Invalid metadata: {}", e)))?;

        // Load schedule
        let schedule = conn
            .query_row(
                r#"
                SELECT schedule_type, cron, run_at, timezone, next_run, last_run, enabled
                FROM task_schedules WHERE task_id = ?1
                "#,
                params![id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, Option<String>>(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, Option<String>>(4)?,
                        row.get::<_, Option<String>>(5)?,
                        row.get::<_, i32>(6)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| TaskError::StorageError(format!("Failed to load schedule: {}", e)))?
            .map(
                |(schedule_type_str, cron, run_at_str, timezone, next_run_str, last_run_str, enabled)| {
                    let schedule_type: ScheduleType = serde_json::from_str(&schedule_type_str).ok()?;
                    let run_at = run_at_str
                        .as_ref()
                        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                        .map(|dt| dt.with_timezone(&chrono::Utc));
                    let next_run = next_run_str
                        .as_ref()
                        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                        .map(|dt| dt.with_timezone(&chrono::Utc));
                    let last_run = last_run_str
                        .as_ref()
                        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                        .map(|dt| dt.with_timezone(&chrono::Utc));

                    Some(TaskSchedule {
                        schedule_type,
                        cron,
                        run_at,
                        timezone,
                        next_run,
                        last_run,
                        enabled: enabled != 0,
                    })
                },
            )
            .flatten();

        // Load dependencies
        let mut stmt = conn
            .prepare(
                r#"
            SELECT dependency_id, dependency_type, condition
            FROM task_dependencies WHERE task_id = ?1
            "#,
            )
            .map_err(|e| TaskError::StorageError(format!("Failed to prepare statement: {}", e)))?;

        let dependencies: Vec<TaskDependency> = stmt
            .query_map(params![id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })
            .map_err(|e| TaskError::StorageError(format!("Failed to query dependencies: {}", e)))?
            .filter_map(|r| r.ok())
            .filter_map(|(dep_id, dep_type_str, cond_str)| {
                let dependency_type: DependencyType = serde_json::from_str(&dep_type_str).ok()?;
                let condition: DependencyCondition = serde_json::from_str(&cond_str).ok()?;
                Some(TaskDependency {
                    task_id: dep_id,
                    dependency_type,
                    condition,
                })
            })
            .collect();

        let dependencies = if dependencies.is_empty() {
            None
        } else {
            Some(dependencies)
        };

        // Load execution config
        let execution = conn
            .query_row(
                r#"
                SELECT command, args, cwd, env, timeout, retries, retry_delay
                FROM task_execution WHERE task_id = ?1
                "#,
                params![id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, Option<String>>(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, Option<i64>>(4)?,
                        row.get::<_, Option<u32>>(5)?,
                        row.get::<_, Option<i64>>(6)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| TaskError::StorageError(format!("Failed to load execution: {}", e)))?
            .map(|(command, args_json, cwd, env_json, timeout, retries, retry_delay)| {
                let args: Option<Vec<String>> = args_json
                    .as_ref()
                    .and_then(|s| serde_json::from_str(s).ok());
                let env = env_json.as_ref().and_then(|s| serde_json::from_str(s).ok());

                ExecutionConfig {
                    command,
                    args,
                    cwd,
                    env,
                    timeout: timeout.map(|t| t as u64),
                    retries,
                    retry_delay: retry_delay.map(|d| d as u64),
                }
            });

        Ok(Some(Task {
            id,
            category,
            task_type,
            title,
            description,
            status,
            priority,
            tags,
            assignee,
            created_by,
            created_at,
            updated_at,
            started_at,
            completed_at,
            due_date,
            estimated_duration,
            queue_position,
            schedule,
            dependencies,
            dependents: None, // Dependents are computed dynamically, not stored
            execution,
            run_id,
            exit_code,
            column_id,
            story_points,
            milestone,
            progress,
            metadata,
        }))
    }

    /// Build WHERE clause for filtering
    fn build_filter_clause(filter: &TaskFilter) -> (String, Vec<Box<dyn rusqlite::ToSql>>) {
        let mut conditions = Vec::new();
        let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if let Some(category) = &filter.category {
            conditions.push("category = ?".to_string());
            params.push(Box::new(serde_json::to_string(category).unwrap()));
        }

        if let Some(statuses) = &filter.status {
            if !statuses.is_empty() {
                let placeholders = statuses.iter().map(|_| "?").collect::<Vec<_>>().join(",");
                conditions.push(format!("status IN ({})", placeholders));
                for status in statuses {
                    params.push(Box::new(serde_json::to_string(status).unwrap()));
                }
            }
        }

        if let Some(priorities) = &filter.priority {
            if !priorities.is_empty() {
                let placeholders = priorities.iter().map(|_| "?").collect::<Vec<_>>().join(",");
                conditions.push(format!("priority IN ({})", placeholders));
                for priority in priorities {
                    params.push(Box::new(*priority as i32));
                }
            }
        }

        if let Some(assignee_id) = &filter.assignee_id {
            conditions.push("assignee_id = ?".to_string());
            params.push(Box::new(assignee_id.clone()));
        }

        if let Some(search) = &filter.search {
            conditions.push("(title LIKE ? OR description LIKE ?)".to_string());
            let search_pattern = format!("%{}%", search);
            params.push(Box::new(search_pattern.clone()));
            params.push(Box::new(search_pattern));
        }

        if let Some(due_before) = &filter.due_before {
            conditions.push("due_date <= ?".to_string());
            params.push(Box::new(due_before.to_rfc3339()));
        }

        if let Some(due_after) = &filter.due_after {
            conditions.push("due_date >= ?".to_string());
            params.push(Box::new(due_after.to_rfc3339()));
        }

        if let Some(column_id) = &filter.column_id {
            conditions.push("column_id = ?".to_string());
            params.push(Box::new(column_id.clone()));
        }

        let where_clause = if conditions.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };

        (where_clause, params)
    }

    /// Build ORDER BY clause for sorting
    fn build_sort_clause(sort: &TaskSort) -> String {
        let field = match sort.field {
            TaskSortField::Priority => "priority",
            TaskSortField::DueDate => "due_date",
            TaskSortField::CreatedAt => "created_at",
            TaskSortField::UpdatedAt => "updated_at",
            TaskSortField::Title => "title",
            TaskSortField::QueuePosition => "queue_position",
        };

        let direction = match sort.direction {
            SortDirection::Asc => "ASC",
            SortDirection::Desc => "DESC",
        };

        format!("ORDER BY {} {}", field, direction)
    }
}

impl rustratify::Provider for SqliteStorage {
    fn name(&self) -> &'static str {
        "sqlite-storage"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[async_trait]
impl TaskStorageProvider for SqliteStorage {
    async fn save(&self, task: &Task) -> TaskResult<()> {
        let mut conn = self.conn.lock().await;
        let tx = conn
            .transaction()
            .map_err(|e| TaskError::StorageError(format!("Failed to begin transaction: {}", e)))?;

        Self::save_task_tx(&tx, task)?;

        tx.commit()
            .map_err(|e| TaskError::StorageError(format!("Failed to commit transaction: {}", e)))?;

        Ok(())
    }

    async fn load(&self, id: &str) -> TaskResult<Option<Task>> {
        let conn = self.conn.lock().await;
        Self::load_task(&conn, id)
    }

    async fn delete(&self, id: &str) -> TaskResult<()> {
        let conn = self.conn.lock().await;

        conn.execute("DELETE FROM tasks WHERE id = ?1", params![id])
            .map_err(|e| TaskError::StorageError(format!("Failed to delete task: {}", e)))?;

        Ok(())
    }

    async fn list(&self, filter: &TaskFilter, sort: &TaskSort) -> TaskResult<Vec<Task>> {
        let conn = self.conn.lock().await;

        let (where_clause, params) = Self::build_filter_clause(filter);
        let order_clause = Self::build_sort_clause(sort);

        let query = format!(
            r#"
            SELECT id FROM tasks
            {}
            {}
            "#,
            where_clause, order_clause
        );

        let mut stmt = conn
            .prepare(&query)
            .map_err(|e| TaskError::StorageError(format!("Failed to prepare query: {}", e)))?;

        // Convert params to references for rusqlite
        let param_refs: Vec<&dyn rusqlite::ToSql> =
            params.iter().map(|p| p.as_ref() as &dyn rusqlite::ToSql).collect();

        let task_ids: Vec<String> = stmt
            .query_map(param_refs.as_slice(), |row| row.get(0))
            .map_err(|e| TaskError::StorageError(format!("Failed to execute query: {}", e)))?
            .filter_map(|r| r.ok())
            .collect();

        // Load full tasks
        let mut tasks = Vec::new();
        for id in task_ids {
            if let Some(task) = Self::load_task(&conn, &id)? {
                tasks.push(task);
            }
        }

        Ok(tasks)
    }

    async fn count(&self, filter: &TaskFilter) -> TaskResult<usize> {
        let conn = self.conn.lock().await;

        let (where_clause, params) = Self::build_filter_clause(filter);

        let query = format!(
            r#"
            SELECT COUNT(*) FROM tasks
            {}
            "#,
            where_clause
        );

        let mut stmt = conn
            .prepare(&query)
            .map_err(|e| TaskError::StorageError(format!("Failed to prepare query: {}", e)))?;

        let param_refs: Vec<&dyn rusqlite::ToSql> =
            params.iter().map(|p| p.as_ref() as &dyn rusqlite::ToSql).collect();

        let count: i64 = stmt
            .query_row(param_refs.as_slice(), |row| row.get(0))
            .map_err(|e| TaskError::StorageError(format!("Failed to execute query: {}", e)))?;

        Ok(count as usize)
    }

    async fn save_batch(&self, tasks: &[Task]) -> TaskResult<()> {
        let mut conn = self.conn.lock().await;
        let tx = conn
            .transaction()
            .map_err(|e| TaskError::StorageError(format!("Failed to begin transaction: {}", e)))?;

        for task in tasks {
            Self::save_task_tx(&tx, task)?;
        }

        tx.commit()
            .map_err(|e| TaskError::StorageError(format!("Failed to commit transaction: {}", e)))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_save_and_load() {
        let storage = SqliteStorage::new_in_memory().unwrap();
        let task = Task::new_project("task-1".to_string(), "Test Task".to_string());

        storage.save(&task).await.unwrap();
        let loaded = storage.load("task-1").await.unwrap();

        assert!(loaded.is_some());
        assert_eq!(loaded.unwrap().title, "Test Task");
    }

    #[tokio::test]
    async fn test_delete() {
        let storage = SqliteStorage::new_in_memory().unwrap();
        let task = Task::new_project("task-1".to_string(), "Test Task".to_string());

        storage.save(&task).await.unwrap();
        storage.delete("task-1").await.unwrap();
        let loaded = storage.load("task-1").await.unwrap();

        assert!(loaded.is_none());
    }

    #[tokio::test]
    async fn test_filter_by_status() {
        let storage = SqliteStorage::new_in_memory().unwrap();

        let mut task1 = Task::new_project("task-1".to_string(), "Task 1".to_string());
        task1.status = TaskStatus::Pending;

        let mut task2 = Task::new_project("task-2".to_string(), "Task 2".to_string());
        task2.status = TaskStatus::Completed;

        storage.save(&task1).await.unwrap();
        storage.save(&task2).await.unwrap();

        let filter = TaskFilter {
            status: Some(vec![TaskStatus::Pending]),
            ..Default::default()
        };
        let sort = TaskSort::default();

        let result = storage.list(&filter, &sort).await.unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id, "task-1");
    }

    #[tokio::test]
    async fn test_count() {
        let storage = SqliteStorage::new_in_memory().unwrap();

        let task1 = Task::new_project("task-1".to_string(), "Task 1".to_string());
        let task2 = Task::new_project("task-2".to_string(), "Task 2".to_string());

        storage.save(&task1).await.unwrap();
        storage.save(&task2).await.unwrap();

        let filter = TaskFilter::default();
        let count = storage.count(&filter).await.unwrap();

        assert_eq!(count, 2);
    }

    #[tokio::test]
    async fn test_save_batch() {
        let storage = SqliteStorage::new_in_memory().unwrap();

        let tasks = vec![
            Task::new_project("task-1".to_string(), "Task 1".to_string()),
            Task::new_project("task-2".to_string(), "Task 2".to_string()),
            Task::new_project("task-3".to_string(), "Task 3".to_string()),
        ];

        storage.save_batch(&tasks).await.unwrap();

        let filter = TaskFilter::default();
        let count = storage.count(&filter).await.unwrap();

        assert_eq!(count, 3);
    }
}
