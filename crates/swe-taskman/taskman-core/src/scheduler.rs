//! Cron-based task scheduler
//!
//! This module provides scheduling functionality using cron expressions.
//! Tasks can be scheduled for one-time or recurring execution.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cron::Schedule;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use taskman_api::Scheduler;
use taskman_common::*;
use tokio::sync::mpsc;

/// Scheduled task entry
struct ScheduleEntry {
    task_id: String,
    schedule: TaskSchedule,
    cron_schedule: Option<Schedule>,
    next_run: DateTime<Utc>,
}

/// Default scheduler implementation
pub struct DefaultScheduler {
    /// Scheduled tasks
    entries: Arc<RwLock<HashMap<String, ScheduleEntry>>>,
    /// Whether the scheduler is running
    running: Arc<AtomicBool>,
    /// Channel to signal triggers
    trigger_tx: Option<mpsc::Sender<String>>,
    /// Callback for triggered tasks
    on_trigger: Arc<RwLock<Option<Box<dyn Fn(String) + Send + Sync>>>>,
}

impl DefaultScheduler {
    pub fn new() -> Self {
        Self {
            entries: Arc::new(RwLock::new(HashMap::new())),
            running: Arc::new(AtomicBool::new(false)),
            trigger_tx: None,
            on_trigger: Arc::new(RwLock::new(None)),
        }
    }

    /// Set the callback for when a task is triggered
    pub fn set_on_trigger<F>(&self, callback: F)
    where
        F: Fn(String) + Send + Sync + 'static,
    {
        let mut on_trigger = self.on_trigger.write();
        *on_trigger = Some(Box::new(callback));
    }

    /// Parse a cron expression
    fn parse_cron(cron_expr: &str) -> TaskResult<Schedule> {
        Schedule::from_str(cron_expr)
            .map_err(|e| TaskError::InvalidCronExpression(e.to_string()))
    }

    /// Calculate the next run time for a schedule
    fn calculate_next_run(schedule: &TaskSchedule) -> TaskResult<DateTime<Utc>> {
        match schedule.schedule_type {
            ScheduleType::Once => {
                schedule
                    .run_at
                    .ok_or_else(|| TaskError::InvalidConfig("One-time schedule requires run_at".to_string()))
            }
            ScheduleType::Recurring => {
                let cron_expr = schedule
                    .cron
                    .as_ref()
                    .ok_or_else(|| TaskError::InvalidConfig("Recurring schedule requires cron".to_string()))?;

                let cron_schedule = Self::parse_cron(cron_expr)?;
                cron_schedule
                    .upcoming(Utc)
                    .next()
                    .ok_or_else(|| TaskError::InvalidCronExpression("No upcoming runs".to_string()))
            }
        }
    }

    /// Check all schedules and trigger due tasks
    async fn check_schedules(&self) {
        let now = Utc::now();
        let mut to_trigger = Vec::new();
        let mut to_update = Vec::new();

        {
            let entries = self.entries.read();
            for (task_id, entry) in entries.iter() {
                if entry.schedule.enabled && entry.next_run <= now {
                    to_trigger.push(task_id.clone());

                    // Calculate next run for recurring schedules
                    if entry.schedule.schedule_type == ScheduleType::Recurring {
                        if let Some(ref cron) = entry.cron_schedule {
                            if let Some(next) = cron.upcoming(Utc).next() {
                                to_update.push((task_id.clone(), next));
                            }
                        }
                    }
                }
            }
        }

        // Update next run times
        {
            let mut entries = self.entries.write();
            for (task_id, next_run) in to_update {
                if let Some(entry) = entries.get_mut(&task_id) {
                    entry.next_run = next_run;
                    entry.schedule.next_run = Some(next_run);
                    entry.schedule.last_run = Some(now);
                }
            }
        }

        // Trigger tasks
        for task_id in to_trigger {
            // Call the trigger callback
            let on_trigger = self.on_trigger.read();
            if let Some(ref callback) = *on_trigger {
                callback(task_id.clone());
            }

            // Send to trigger channel if available
            if let Some(ref tx) = self.trigger_tx {
                let _ = tx.send(task_id).await;
            }
        }
    }
}

impl Default for DefaultScheduler {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Scheduler for DefaultScheduler {
    async fn schedule(&self, task_id: &str, schedule: TaskSchedule) -> TaskResult<()> {
        let next_run = Self::calculate_next_run(&schedule)?;

        let cron_schedule = if schedule.schedule_type == ScheduleType::Recurring {
            schedule
                .cron
                .as_ref()
                .map(|c| Self::parse_cron(c))
                .transpose()?
        } else {
            None
        };

        let entry = ScheduleEntry {
            task_id: task_id.to_string(),
            schedule: TaskSchedule {
                next_run: Some(next_run),
                ..schedule
            },
            cron_schedule,
            next_run,
        };

        let mut entries = self.entries.write();
        entries.insert(task_id.to_string(), entry);

        Ok(())
    }

    async fn unschedule(&self, task_id: &str) -> TaskResult<()> {
        let mut entries = self.entries.write();
        entries.remove(task_id);
        Ok(())
    }

    async fn get_next_runs(
        &self,
        limit: usize,
    ) -> TaskResult<Vec<(String, DateTime<Utc>)>> {
        let entries = self.entries.read();

        let mut runs: Vec<(String, DateTime<Utc>)> = entries
            .values()
            .filter(|e| e.schedule.enabled)
            .map(|e| (e.task_id.clone(), e.next_run))
            .collect();

        // Sort by next run time
        runs.sort_by(|a, b| a.1.cmp(&b.1));

        // Take only the requested number
        runs.truncate(limit);

        Ok(runs)
    }

    async fn trigger(&self, task_id: &str) -> TaskResult<()> {
        // Call the trigger callback directly
        let on_trigger = self.on_trigger.read();
        if let Some(ref callback) = *on_trigger {
            callback(task_id.to_string());
        }

        // Update last_run
        let mut entries = self.entries.write();
        if let Some(entry) = entries.get_mut(task_id) {
            entry.schedule.last_run = Some(Utc::now());
        }

        Ok(())
    }

    async fn is_scheduled(&self, task_id: &str) -> TaskResult<bool> {
        let entries = self.entries.read();
        Ok(entries.contains_key(task_id))
    }

    async fn start(&self) -> TaskResult<()> {
        if self.running.swap(true, Ordering::SeqCst) {
            // Already running
            return Ok(());
        }

        let running = Arc::clone(&self.running);
        let entries = Arc::clone(&self.entries);
        let on_trigger = Arc::clone(&self.on_trigger);

        // Spawn the scheduler loop
        tokio::spawn(async move {
            while running.load(Ordering::SeqCst) {
                // Check schedules every second
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

                let now = Utc::now();
                let mut to_trigger = Vec::new();
                let mut to_update = Vec::new();

                {
                    let entries_read = entries.read();
                    for (task_id, entry) in entries_read.iter() {
                        if entry.schedule.enabled && entry.next_run <= now {
                            to_trigger.push(task_id.clone());

                            if entry.schedule.schedule_type == ScheduleType::Recurring {
                                if let Some(ref cron) = entry.cron_schedule {
                                    if let Some(next) = cron.upcoming(Utc).next() {
                                        to_update.push((task_id.clone(), next));
                                    }
                                }
                            }
                        }
                    }
                }

                // Update next run times
                {
                    let mut entries_write = entries.write();
                    for (task_id, next_run) in to_update {
                        if let Some(entry) = entries_write.get_mut(&task_id) {
                            entry.next_run = next_run;
                            entry.schedule.next_run = Some(next_run);
                            entry.schedule.last_run = Some(now);
                        }
                    }
                }

                // Trigger tasks
                for task_id in to_trigger {
                    let callback = on_trigger.read();
                    if let Some(ref cb) = *callback {
                        cb(task_id);
                    }
                }
            }

            tracing::info!("Scheduler stopped");
        });

        Ok(())
    }

    async fn stop(&self) -> TaskResult<()> {
        self.running.store(false, Ordering::SeqCst);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[tokio::test]
    async fn test_schedule_once() {
        let scheduler = DefaultScheduler::new();

        let future_time = Utc::now() + chrono::Duration::hours(1);
        let schedule = TaskSchedule {
            schedule_type: ScheduleType::Once,
            run_at: Some(future_time),
            enabled: true,
            ..Default::default()
        };

        scheduler.schedule("task-1", schedule).await.unwrap();
        assert!(scheduler.is_scheduled("task-1").await.unwrap());

        let runs = scheduler.get_next_runs(10).await.unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].0, "task-1");
    }

    #[tokio::test]
    async fn test_schedule_recurring() {
        let scheduler = DefaultScheduler::new();

        let schedule = TaskSchedule {
            schedule_type: ScheduleType::Recurring,
            cron: Some("0 * * * *".to_string()), // Every hour
            enabled: true,
            ..Default::default()
        };

        scheduler.schedule("task-1", schedule).await.unwrap();
        assert!(scheduler.is_scheduled("task-1").await.unwrap());
    }

    #[tokio::test]
    async fn test_unschedule() {
        let scheduler = DefaultScheduler::new();

        let schedule = TaskSchedule {
            schedule_type: ScheduleType::Once,
            run_at: Some(Utc::now() + chrono::Duration::hours(1)),
            enabled: true,
            ..Default::default()
        };

        scheduler.schedule("task-1", schedule).await.unwrap();
        scheduler.unschedule("task-1").await.unwrap();

        assert!(!scheduler.is_scheduled("task-1").await.unwrap());
    }

    #[tokio::test]
    async fn test_trigger_callback() {
        let scheduler = DefaultScheduler::new();
        let triggered = Arc::new(AtomicUsize::new(0));
        let triggered_clone = Arc::clone(&triggered);

        scheduler.set_on_trigger(move |_| {
            triggered_clone.fetch_add(1, Ordering::SeqCst);
        });

        scheduler.trigger("task-1").await.unwrap();

        assert_eq!(triggered.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn test_invalid_cron() {
        let scheduler = DefaultScheduler::new();

        let schedule = TaskSchedule {
            schedule_type: ScheduleType::Recurring,
            cron: Some("invalid cron".to_string()),
            enabled: true,
            ..Default::default()
        };

        let result = scheduler.schedule("task-1", schedule).await;
        assert!(result.is_err());
    }
}
