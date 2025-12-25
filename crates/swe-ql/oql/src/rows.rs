//! Row types for OQL query results

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Metric row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricRow {
    pub name: String,
    pub metric_type: String,
    pub value: f64,
    pub labels: HashMap<String, String>,
    pub timestamp: String,
}

impl MetricRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["name", "type", "value", "labels", "timestamp"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "type" => Some(self.metric_type.clone()),
            "value" => Some(self.value.to_string()),
            "labels" => Some(serde_json::to_string(&self.labels).unwrap_or_default()),
            "timestamp" => Some(self.timestamp.clone()),
            _ => None,
        }
    }
}

/// Log row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogRow {
    pub timestamp: String,
    pub level: String,
    pub message: String,
    pub source: String,
    pub trace_id: Option<String>,
    pub span_id: Option<String>,
}

impl LogRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["timestamp", "level", "message", "source", "trace_id", "span_id"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "timestamp" => Some(self.timestamp.clone()),
            "level" => Some(self.level.clone()),
            "message" => Some(self.message.clone()),
            "source" => Some(self.source.clone()),
            "trace_id" => self.trace_id.clone(),
            "span_id" => self.span_id.clone(),
            _ => None,
        }
    }
}

/// Trace row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceRow {
    pub trace_id: String,
    pub span_id: String,
    pub parent_span_id: Option<String>,
    pub operation: String,
    pub service: String,
    pub duration_ms: f64,
    pub status: String,
    pub timestamp: String,
}

impl TraceRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "trace_id",
            "span_id",
            "parent_span_id",
            "operation",
            "service",
            "duration_ms",
            "status",
            "timestamp",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "trace_id" => Some(self.trace_id.clone()),
            "span_id" => Some(self.span_id.clone()),
            "parent_span_id" => self.parent_span_id.clone(),
            "operation" => Some(self.operation.clone()),
            "service" => Some(self.service.clone()),
            "duration_ms" => Some(self.duration_ms.to_string()),
            "status" => Some(self.status.clone()),
            "timestamp" => Some(self.timestamp.clone()),
            _ => None,
        }
    }
}

/// Span row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpanRow {
    pub span_id: String,
    pub trace_id: String,
    pub operation: String,
    pub service: String,
    pub start_time: String,
    pub duration_ms: f64,
    pub status: String,
    pub tags: HashMap<String, String>,
}

impl SpanRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "span_id",
            "trace_id",
            "operation",
            "service",
            "start_time",
            "duration_ms",
            "status",
            "tags",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "span_id" => Some(self.span_id.clone()),
            "trace_id" => Some(self.trace_id.clone()),
            "operation" => Some(self.operation.clone()),
            "service" => Some(self.service.clone()),
            "start_time" => Some(self.start_time.clone()),
            "duration_ms" => Some(self.duration_ms.to_string()),
            "status" => Some(self.status.clone()),
            "tags" => Some(serde_json::to_string(&self.tags).unwrap_or_default()),
            _ => None,
        }
    }
}

/// Alert row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertRow {
    pub name: String,
    pub severity: String,
    pub status: String,
    pub message: String,
    pub source: String,
    pub fired_at: String,
    pub resolved_at: Option<String>,
}

impl AlertRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "name",
            "severity",
            "status",
            "message",
            "source",
            "fired_at",
            "resolved_at",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "severity" => Some(self.severity.clone()),
            "status" => Some(self.status.clone()),
            "message" => Some(self.message.clone()),
            "source" => Some(self.source.clone()),
            "fired_at" => Some(self.fired_at.clone()),
            "resolved_at" => self.resolved_at.clone(),
            _ => None,
        }
    }
}

/// Dashboard row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardRow {
    pub id: String,
    pub name: String,
    pub description: String,
    pub panels_count: u32,
    pub created_at: String,
    pub updated_at: String,
}

impl DashboardRow {
    pub fn columns() -> Vec<&'static str> {
        vec!["id", "name", "description", "panels_count", "created_at", "updated_at"]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "id" => Some(self.id.clone()),
            "name" => Some(self.name.clone()),
            "description" => Some(self.description.clone()),
            "panels_count" => Some(self.panels_count.to_string()),
            "created_at" => Some(self.created_at.clone()),
            "updated_at" => Some(self.updated_at.clone()),
            _ => None,
        }
    }
}

/// Service row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceRow {
    pub name: String,
    pub status: String,
    pub request_rate: f64,
    pub error_rate: f64,
    pub latency_p50: f64,
    pub latency_p99: f64,
}

impl ServiceRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "name",
            "status",
            "request_rate",
            "error_rate",
            "latency_p50",
            "latency_p99",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "status" => Some(self.status.clone()),
            "request_rate" => Some(self.request_rate.to_string()),
            "error_rate" => Some(self.error_rate.to_string()),
            "latency_p50" => Some(self.latency_p50.to_string()),
            "latency_p99" => Some(self.latency_p99.to_string()),
            _ => None,
        }
    }
}

/// Health check row returned from SELECT queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckRow {
    pub name: String,
    pub target: String,
    pub status: String,
    pub latency_ms: f64,
    pub last_check: String,
    pub consecutive_failures: u32,
}

impl HealthCheckRow {
    pub fn columns() -> Vec<&'static str> {
        vec![
            "name",
            "target",
            "status",
            "latency_ms",
            "last_check",
            "consecutive_failures",
        ]
    }

    pub fn get(&self, column: &str) -> Option<String> {
        match column {
            "name" => Some(self.name.clone()),
            "target" => Some(self.target.clone()),
            "status" => Some(self.status.clone()),
            "latency_ms" => Some(self.latency_ms.to_string()),
            "last_check" => Some(self.last_check.clone()),
            "consecutive_failures" => Some(self.consecutive_failures.to_string()),
            _ => None,
        }
    }
}

/// Generic row enum for query results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OqlRow {
    Metric(MetricRow),
    Log(LogRow),
    Trace(TraceRow),
    Span(SpanRow),
    Alert(AlertRow),
    Dashboard(DashboardRow),
    Service(ServiceRow),
    HealthCheck(HealthCheckRow),
}

impl OqlRow {
    pub fn get(&self, column: &str) -> Option<String> {
        match self {
            OqlRow::Metric(r) => r.get(column),
            OqlRow::Log(r) => r.get(column),
            OqlRow::Trace(r) => r.get(column),
            OqlRow::Span(r) => r.get(column),
            OqlRow::Alert(r) => r.get(column),
            OqlRow::Dashboard(r) => r.get(column),
            OqlRow::Service(r) => r.get(column),
            OqlRow::HealthCheck(r) => r.get(column),
        }
    }
}
