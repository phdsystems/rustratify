//! Token types for lexical analysis

use serde::{Deserialize, Serialize};

/// Span in source text
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

/// Token kinds
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TokenKind {
    // SQL Keywords
    Select, From, Where, Insert, Into, Update, Delete,
    Set, Values, Order, By, Asc, Desc, Limit, Offset, As,
    And, Or, Not, Between, In, Like, Is, Null, True, False,

    // Git Keywords
    Rebase, On, Stash, Push, Pull, Fetch, Force, Prune,
    Pop, Apply, CherryPick, Merge, Checkout, Reset,

    // Docker Keywords
    Start, Stop, Restart, Remove, Exec, Build, Create,
    Container, Image, Volume, Network, Compose, Up, Down,

    // Kubernetes Keywords
    Scale, Logs, Describe, Rollout, Undo,
    Pod, Deployment, StatefulSet, ConfigMap, Secret, Namespace, Node, Ingress, Job, CronJob,

    // Observability Keywords
    Ack, Silence, Query, Alert,
    Metric, Trace, Span, Dashboard, HealthCheck,

    // Infrastructure Keywords
    Terminate, Snapshot, Invalidate,
    Instance, Vpc, Subnet, SecurityGroup, LoadBalancer, Storage, DnsRecord, Certificate, Database, Cache,

    // Additional Keywords
    To, Tail, Follow, Message, Pattern, Severity, When, For, Duration, Revision, File, Of, With,

    // Tables
    Commits, Branches, Tags, Diff, Blame, Status, Log,
    Remotes, Stashes, Files, Symbols, References, Imports,
    // Docker Tables
    Containers, Images, Volumes, Networks, Services,
    // Kubernetes Tables
    Pods, Deployments, StatefulSets, ConfigMaps, Secrets, Namespaces, Nodes, Ingresses, Jobs, CronJobs,
    // Observability Tables
    Metrics, Traces, Spans, Alerts, Dashboards, HealthChecks,
    // Infrastructure Tables
    Instances, Vpcs, Subnets, SecurityGroups, LoadBalancers, DnsRecords, Certificates, Databases, Caches,

    // Literals
    Identifier(String),
    String(String),
    Number(i64),
    Float(f64),

    // Operators
    Equals, NotEquals, LessThan, GreaterThan, LessOrEqual, GreaterOrEqual,

    // Delimiters
    Comma, Semicolon, Colon, Dot, Star,
    OpenParen, CloseParen, OpenBracket, CloseBracket,

    // Special
    Eof,
}

/// Token with kind, span, and literal
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    pub literal: String,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span, literal: impl Into<String>) -> Self {
        Self { kind, span, literal: literal.into() }
    }

    pub fn eof(position: usize) -> Self {
        Self {
            kind: TokenKind::Eof,
            span: Span::new(position, position),
            literal: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_span_new() {
        let span = Span::new(0, 5);
        assert_eq!(span.start, 0);
        assert_eq!(span.end, 5);
    }

    #[test]
    fn test_span_empty() {
        let span = Span::new(3, 3);
        assert_eq!(span.start, span.end);
    }

    #[test]
    fn test_token_new() {
        let token = Token::new(
            TokenKind::Select,
            Span::new(0, 6),
            "SELECT",
        );
        assert_eq!(token.kind, TokenKind::Select);
        assert_eq!(token.literal, "SELECT");
    }

    #[test]
    fn test_token_eof() {
        let token = Token::eof(100);
        assert_eq!(token.kind, TokenKind::Eof);
        assert_eq!(token.span.start, 100);
    }
}
