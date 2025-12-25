//! Scheduler Unit Tests
//!
//! Comprehensive tests for the DefaultScheduler implementation.

use taskman_api::Scheduler;
use taskman_common::*;
use taskman_core::DefaultScheduler;

/// Helper to create a one-time schedule
fn once_schedule(run_at: chrono::DateTime<chrono::Utc>) -> TaskSchedule {
    TaskSchedule {
        schedule_type: ScheduleType::Once,
        cron: None,
        run_at: Some(run_at),
        timezone: None,
        next_run: None,
        last_run: None,
        enabled: true,
    }
}

/// Helper to create a recurring schedule
fn recurring_schedule(cron: &str) -> TaskSchedule {
    TaskSchedule {
        schedule_type: ScheduleType::Recurring,
        cron: Some(cron.to_string()),
        run_at: None,
        timezone: None,
        next_run: None,
        last_run: None,
        enabled: true,
    }
}

mod scheduling_operations {
    use super::*;

    #[tokio::test]
    async fn test_schedule_task() {
        let scheduler = DefaultScheduler::new();
        let schedule = recurring_schedule("0 * * * *"); // Every hour

        scheduler.schedule("task-1", schedule).await.unwrap();

        let is_scheduled = scheduler.is_scheduled("task-1").await.unwrap();
        assert!(is_scheduled);
    }

    #[tokio::test]
    async fn test_unschedule_task() {
        let scheduler = DefaultScheduler::new();
        let schedule = recurring_schedule("0 * * * *");

        scheduler.schedule("task-1", schedule).await.unwrap();
        scheduler.unschedule("task-1").await.unwrap();

        let is_scheduled = scheduler.is_scheduled("task-1").await.unwrap();
        assert!(!is_scheduled);
    }

    #[tokio::test]
    async fn test_is_scheduled_returns_false_for_unknown() {
        let scheduler = DefaultScheduler::new();

        let is_scheduled = scheduler.is_scheduled("nonexistent").await.unwrap();
        assert!(!is_scheduled);
    }

    #[tokio::test]
    async fn test_schedule_multiple_tasks() {
        let scheduler = DefaultScheduler::new();

        scheduler
            .schedule("task-1", recurring_schedule("0 * * * *"))
            .await
            .unwrap();
        scheduler
            .schedule("task-2", recurring_schedule("30 * * * *"))
            .await
            .unwrap();
        scheduler
            .schedule("task-3", recurring_schedule("*/15 * * * *"))
            .await
            .unwrap();

        assert!(scheduler.is_scheduled("task-1").await.unwrap());
        assert!(scheduler.is_scheduled("task-2").await.unwrap());
        assert!(scheduler.is_scheduled("task-3").await.unwrap());
    }
}

mod cron_expressions {
    use super::*;

    #[tokio::test]
    async fn test_valid_cron_expressions() {
        let scheduler = DefaultScheduler::new();

        let valid_crons = [
            "* * * * *",       // Every minute
            "0 * * * *",       // Every hour
            "0 0 * * *",       // Every day at midnight
            "0 0 * * 0",       // Every Sunday at midnight
            "0 0 1 * *",       // First day of every month
            "*/5 * * * *",     // Every 5 minutes
            "0 9-17 * * 1-5",  // Every hour 9-17, Mon-Fri
        ];

        for cron in valid_crons {
            let schedule = recurring_schedule(cron);
            let result = scheduler.schedule(&format!("task-{}", cron), schedule).await;
            assert!(result.is_ok(), "Failed for cron: {}", cron);
        }
    }

    #[tokio::test]
    async fn test_invalid_cron_expression() {
        let scheduler = DefaultScheduler::new();

        let schedule = recurring_schedule("invalid cron");
        let result = scheduler.schedule("task-1", schedule).await;

        assert!(result.is_err());
    }
}

mod next_runs {
    use super::*;
    use chrono::{Duration, Utc};

    #[tokio::test]
    async fn test_get_next_runs() {
        let scheduler = DefaultScheduler::new();

        // Schedule tasks at different intervals
        scheduler
            .schedule("task-every-minute", recurring_schedule("* * * * *"))
            .await
            .unwrap();
        scheduler
            .schedule("task-every-hour", recurring_schedule("0 * * * *"))
            .await
            .unwrap();

        let next_runs = scheduler.get_next_runs(10).await.unwrap();

        // Should have entries for both tasks
        assert!(!next_runs.is_empty());

        // All times should be in the future
        let now = Utc::now();
        for (_, time) in &next_runs {
            assert!(*time >= now);
        }
    }

    #[tokio::test]
    async fn test_next_runs_limit() {
        let scheduler = DefaultScheduler::new();

        scheduler
            .schedule("task-1", recurring_schedule("* * * * *"))
            .await
            .unwrap();

        let next_5 = scheduler.get_next_runs(5).await.unwrap();
        assert!(next_5.len() <= 5);

        let next_10 = scheduler.get_next_runs(10).await.unwrap();
        assert!(next_10.len() <= 10);
    }

    #[tokio::test]
    async fn test_once_schedule_next_run() {
        let scheduler = DefaultScheduler::new();

        let future_time = Utc::now() + Duration::hours(1);
        scheduler
            .schedule("task-once", once_schedule(future_time))
            .await
            .unwrap();

        let next_runs = scheduler.get_next_runs(5).await.unwrap();

        // Should include the one-time scheduled task
        let task_run = next_runs.iter().find(|(id, _)| id == "task-once");
        assert!(task_run.is_some());

        // The time should match (approximately - within a minute)
        let (_, scheduled_time) = task_run.unwrap();
        let diff = (*scheduled_time - future_time).num_seconds().abs();
        assert!(diff < 60, "Time difference too large: {} seconds", diff);
    }
}

mod schedule_types {
    use super::*;
    use chrono::{Duration, Utc};

    #[tokio::test]
    async fn test_one_time_schedule() {
        let scheduler = DefaultScheduler::new();

        let run_time = Utc::now() + Duration::hours(2);
        let schedule = once_schedule(run_time);

        scheduler.schedule("task-once", schedule).await.unwrap();
        assert!(scheduler.is_scheduled("task-once").await.unwrap());
    }

    #[tokio::test]
    async fn test_recurring_schedule() {
        let scheduler = DefaultScheduler::new();

        let schedule = recurring_schedule("0 0 * * *"); // Daily at midnight
        scheduler.schedule("task-daily", schedule).await.unwrap();

        assert!(scheduler.is_scheduled("task-daily").await.unwrap());
    }

    #[tokio::test]
    async fn test_disabled_schedule() {
        let scheduler = DefaultScheduler::new();

        let mut schedule = recurring_schedule("* * * * *");
        schedule.enabled = false;

        scheduler.schedule("task-disabled", schedule).await.unwrap();

        // Task is scheduled but disabled
        assert!(scheduler.is_scheduled("task-disabled").await.unwrap());

        // Should not appear in next runs
        let next_runs = scheduler.get_next_runs(100).await.unwrap();
        let has_disabled = next_runs.iter().any(|(id, _)| id == "task-disabled");
        assert!(!has_disabled);
    }
}

mod edge_cases {
    use super::*;
    use chrono::{Duration, Utc};

    #[tokio::test]
    async fn test_schedule_past_time() {
        let scheduler = DefaultScheduler::new();

        let past_time = Utc::now() - Duration::hours(1);
        let schedule = once_schedule(past_time);

        // Should still be allowed to schedule (for immediate execution)
        let result = scheduler.schedule("task-past", schedule).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_reschedule_task() {
        let scheduler = DefaultScheduler::new();

        // Schedule initially
        scheduler
            .schedule("task-1", recurring_schedule("0 * * * *"))
            .await
            .unwrap();

        // Reschedule with different cron
        scheduler
            .schedule("task-1", recurring_schedule("30 * * * *"))
            .await
            .unwrap();

        // Should still be scheduled
        assert!(scheduler.is_scheduled("task-1").await.unwrap());
    }

    #[tokio::test]
    async fn test_empty_scheduler() {
        let scheduler = DefaultScheduler::new();

        let next_runs = scheduler.get_next_runs(10).await.unwrap();
        assert!(next_runs.is_empty());
    }
}
