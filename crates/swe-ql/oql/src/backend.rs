//! Observability Backend trait definition

use async_trait::async_trait;
use ql_api::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Filters for metric queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricFilters {
    pub name_pattern: Option<String>,
    pub labels: Option<HashMap<String, String>>,
    pub time_range: Option<TimeRange>,
}

/// Filters for log queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogFilters {
    pub level: Option<String>,
    pub source: Option<String>,
    pub message_pattern: Option<String>,
    pub trace_id: Option<String>,
    pub time_range: Option<TimeRange>,
    pub limit: Option<usize>,
}

/// Filters for trace queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceFilters {
    pub trace_id: Option<String>,
    pub service: Option<String>,
    pub operation: Option<String>,
    pub time_range: Option<TimeRange>,
}

/// Filters for span queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpanFilters {
    pub trace_id: String,
}

/// Filters for alert queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertFilters {
    pub status: Option<String>,
    pub severity: Option<String>,
}

/// Time range for queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: String,
    pub end: String,
}

/// Alert definition for CREATE ALERT operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertDefinition {
    pub name: String,
    pub query: String,
    pub condition: String,
    pub threshold: f64,
    pub severity: String,
    pub message: String,
}

/// Metric data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricData {
    pub name: String,
    pub metric_type: String,
    pub value: f64,
    pub labels: HashMap<String, String>,
    pub timestamp: String,
}

/// Log data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogData {
    pub timestamp: String,
    pub level: String,
    pub message: String,
    pub source: String,
    pub trace_id: Option<String>,
    pub span_id: Option<String>,
}

/// Trace data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceData {
    pub trace_id: String,
    pub span_id: String,
    pub parent_span_id: Option<String>,
    pub operation: String,
    pub service: String,
    pub duration_ms: f64,
    pub status: String,
    pub timestamp: String,
}

/// Span data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpanData {
    pub span_id: String,
    pub trace_id: String,
    pub operation: String,
    pub service: String,
    pub start_time: String,
    pub duration_ms: f64,
    pub status: String,
    pub tags: HashMap<String, String>,
}

/// Alert data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertData {
    pub name: String,
    pub severity: String,
    pub status: String,
    pub message: String,
    pub source: String,
    pub fired_at: String,
    pub resolved_at: Option<String>,
}

/// Dashboard data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardData {
    pub id: String,
    pub name: String,
    pub description: String,
    pub panels_count: u32,
    pub created_at: String,
    pub updated_at: String,
}

/// Service data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceData {
    pub name: String,
    pub status: String,
    pub request_rate: f64,
    pub error_rate: f64,
    pub latency_p50: f64,
    pub latency_p99: f64,
}

/// Health check data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckData {
    pub name: String,
    pub target: String,
    pub status: String,
    pub latency_ms: f64,
    pub last_check: String,
    pub consecutive_failures: u32,
}

/// Trait for observability backends (Prometheus, Grafana, Jaeger, etc.)
#[async_trait]
pub trait ObservabilityBackend: Send + Sync {
    /// Query metrics with filters
    async fn query_metrics(&self, filters: Option<&MetricFilters>) -> Result<Vec<MetricData>>;

    /// Query logs with filters
    async fn query_logs(&self, filters: Option<&LogFilters>) -> Result<Vec<LogData>>;

    /// Query traces with filters
    async fn query_traces(&self, filters: Option<&TraceFilters>) -> Result<Vec<TraceData>>;

    /// Query spans for a specific trace
    async fn query_spans(&self, filters: Option<&SpanFilters>) -> Result<Vec<SpanData>>;

    /// Query alerts with filters
    async fn query_alerts(&self, filters: Option<&AlertFilters>) -> Result<Vec<AlertData>>;

    /// Query dashboards
    async fn query_dashboards(&self) -> Result<Vec<DashboardData>>;

    /// Query services
    async fn query_services(&self) -> Result<Vec<ServiceData>>;

    /// Query health checks
    async fn query_health_checks(&self) -> Result<Vec<HealthCheckData>>;

    /// Create a new alert
    async fn create_alert(&self, alert: &AlertDefinition) -> Result<()>;

    /// Acknowledge an alert
    async fn acknowledge_alert(&self, alert_id: &str) -> Result<()>;

    /// Silence an alert for a duration
    async fn silence_alert(&self, alert_id: &str, duration: &str) -> Result<()>;
}

/// Mock implementation of ObservabilityBackend for testing and development
#[derive(Debug, Clone)]
pub struct MockObservabilityBackend;

impl MockObservabilityBackend {
    /// Create a new mock backend
    pub fn new() -> Self {
        Self
    }
}

impl Default for MockObservabilityBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ObservabilityBackend for MockObservabilityBackend {
    async fn query_metrics(&self, _filters: Option<&MetricFilters>) -> Result<Vec<MetricData>> {
        let mut labels = HashMap::new();
        labels.insert("service".to_string(), "api-server".to_string());
        labels.insert("env".to_string(), "production".to_string());

        Ok(vec![
            MetricData {
                name: "http_requests_total".to_string(),
                metric_type: "counter".to_string(),
                value: 15234.0,
                labels: labels.clone(),
                timestamp: "2025-12-24T10:00:00Z".to_string(),
            },
            MetricData {
                name: "http_request_duration_seconds".to_string(),
                metric_type: "histogram".to_string(),
                value: 0.145,
                labels: labels.clone(),
                timestamp: "2025-12-24T10:00:00Z".to_string(),
            },
            MetricData {
                name: "cpu_usage_percent".to_string(),
                metric_type: "gauge".to_string(),
                value: 42.5,
                labels,
                timestamp: "2025-12-24T10:00:00Z".to_string(),
            },
        ])
    }

    async fn query_logs(&self, _filters: Option<&LogFilters>) -> Result<Vec<LogData>> {
        Ok(vec![
            LogData {
                timestamp: "2025-12-24T10:00:00Z".to_string(),
                level: "error".to_string(),
                message: "Database connection timeout".to_string(),
                source: "api-server".to_string(),
                trace_id: Some("trace-123".to_string()),
                span_id: Some("span-456".to_string()),
            },
            LogData {
                timestamp: "2025-12-24T10:00:01Z".to_string(),
                level: "warn".to_string(),
                message: "High memory usage detected".to_string(),
                source: "worker-service".to_string(),
                trace_id: None,
                span_id: None,
            },
            LogData {
                timestamp: "2025-12-24T10:00:02Z".to_string(),
                level: "info".to_string(),
                message: "Request completed successfully".to_string(),
                source: "api-server".to_string(),
                trace_id: Some("trace-123".to_string()),
                span_id: Some("span-789".to_string()),
            },
        ])
    }

    async fn query_traces(&self, _filters: Option<&TraceFilters>) -> Result<Vec<TraceData>> {
        Ok(vec![
            TraceData {
                trace_id: "trace-123".to_string(),
                span_id: "span-456".to_string(),
                parent_span_id: None,
                operation: "GET /api/users".to_string(),
                service: "api-server".to_string(),
                duration_ms: 145.3,
                status: "ok".to_string(),
                timestamp: "2025-12-24T10:00:00Z".to_string(),
            },
            TraceData {
                trace_id: "trace-123".to_string(),
                span_id: "span-789".to_string(),
                parent_span_id: Some("span-456".to_string()),
                operation: "SELECT FROM users".to_string(),
                service: "database".to_string(),
                duration_ms: 32.1,
                status: "ok".to_string(),
                timestamp: "2025-12-24T10:00:00Z".to_string(),
            },
        ])
    }

    async fn query_spans(&self, _filters: Option<&SpanFilters>) -> Result<Vec<SpanData>> {
        let mut tags = HashMap::new();
        tags.insert("http.method".to_string(), "GET".to_string());
        tags.insert("http.status".to_string(), "200".to_string());

        Ok(vec![
            SpanData {
                span_id: "span-456".to_string(),
                trace_id: "trace-123".to_string(),
                operation: "GET /api/users".to_string(),
                service: "api-server".to_string(),
                start_time: "2025-12-24T10:00:00Z".to_string(),
                duration_ms: 145.3,
                status: "ok".to_string(),
                tags: tags.clone(),
            },
            SpanData {
                span_id: "span-789".to_string(),
                trace_id: "trace-123".to_string(),
                operation: "SELECT FROM users".to_string(),
                service: "database".to_string(),
                start_time: "2025-12-24T10:00:00.050Z".to_string(),
                duration_ms: 32.1,
                status: "ok".to_string(),
                tags,
            },
        ])
    }

    async fn query_alerts(&self, _filters: Option<&AlertFilters>) -> Result<Vec<AlertData>> {
        Ok(vec![
            AlertData {
                name: "high_error_rate".to_string(),
                severity: "critical".to_string(),
                status: "firing".to_string(),
                message: "Error rate exceeded 5%".to_string(),
                source: "api-server".to_string(),
                fired_at: "2025-12-24T09:45:00Z".to_string(),
                resolved_at: None,
            },
            AlertData {
                name: "high_cpu_usage".to_string(),
                severity: "warning".to_string(),
                status: "resolved".to_string(),
                message: "CPU usage above 80%".to_string(),
                source: "worker-service".to_string(),
                fired_at: "2025-12-24T09:30:00Z".to_string(),
                resolved_at: Some("2025-12-24T09:50:00Z".to_string()),
            },
        ])
    }

    async fn query_dashboards(&self) -> Result<Vec<DashboardData>> {
        Ok(vec![
            DashboardData {
                id: "dash-1".to_string(),
                name: "System Overview".to_string(),
                description: "Overall system health and performance metrics".to_string(),
                panels_count: 12,
                created_at: "2025-01-01T00:00:00Z".to_string(),
                updated_at: "2025-12-24T09:00:00Z".to_string(),
            },
            DashboardData {
                id: "dash-2".to_string(),
                name: "API Monitoring".to_string(),
                description: "API request rates, latencies, and errors".to_string(),
                panels_count: 8,
                created_at: "2025-01-15T00:00:00Z".to_string(),
                updated_at: "2025-12-23T14:30:00Z".to_string(),
            },
        ])
    }

    async fn query_services(&self) -> Result<Vec<ServiceData>> {
        Ok(vec![
            ServiceData {
                name: "api-server".to_string(),
                status: "healthy".to_string(),
                request_rate: 125.5,
                error_rate: 0.03,
                latency_p50: 45.2,
                latency_p99: 156.7,
            },
            ServiceData {
                name: "worker-service".to_string(),
                status: "healthy".to_string(),
                request_rate: 45.2,
                error_rate: 0.01,
                latency_p50: 120.5,
                latency_p99: 450.3,
            },
            ServiceData {
                name: "database".to_string(),
                status: "degraded".to_string(),
                request_rate: 350.8,
                error_rate: 0.02,
                latency_p50: 15.3,
                latency_p99: 95.4,
            },
        ])
    }

    async fn query_health_checks(&self) -> Result<Vec<HealthCheckData>> {
        Ok(vec![
            HealthCheckData {
                name: "api-server-health".to_string(),
                target: "http://api-server:8080/health".to_string(),
                status: "passing".to_string(),
                latency_ms: 12.3,
                last_check: "2025-12-24T10:00:00Z".to_string(),
                consecutive_failures: 0,
            },
            HealthCheckData {
                name: "database-health".to_string(),
                target: "postgres://database:5432".to_string(),
                status: "warning".to_string(),
                latency_ms: 250.5,
                last_check: "2025-12-24T10:00:00Z".to_string(),
                consecutive_failures: 2,
            },
        ])
    }

    async fn create_alert(&self, alert: &AlertDefinition) -> Result<()> {
        // In a real implementation, this would create the alert in the backend
        // For now, we just validate the alert definition
        if alert.name.is_empty() {
            return Err(ql_api::QlError::Other("Alert name cannot be empty".into()));
        }
        if alert.condition.is_empty() {
            return Err(ql_api::QlError::Other("Alert condition cannot be empty".into()));
        }
        Ok(())
    }

    async fn acknowledge_alert(&self, alert_id: &str) -> Result<()> {
        // In a real implementation, this would acknowledge the alert in the backend
        if alert_id.is_empty() {
            return Err(ql_api::QlError::Other("Alert ID cannot be empty".into()));
        }
        Ok(())
    }

    async fn silence_alert(&self, alert_id: &str, duration: &str) -> Result<()> {
        // In a real implementation, this would silence the alert in the backend
        if alert_id.is_empty() {
            return Err(ql_api::QlError::Other("Alert ID cannot be empty".into()));
        }
        if duration.is_empty() {
            return Err(ql_api::QlError::Other("Duration cannot be empty".into()));
        }
        Ok(())
    }
}
