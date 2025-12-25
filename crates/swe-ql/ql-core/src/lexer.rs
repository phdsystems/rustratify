//! Lexer - tokenizes query strings

use crate::{Token, TokenKind, Span};
use ql_api::{QlError, Result};

pub struct Lexer {
    input: Vec<char>,
    pos: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            pos: 0,
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token()?;
            let is_eof = token.kind == TokenKind::Eof;
            tokens.push(token);
            if is_eof {
                break;
            }
        }
        Ok(tokens)
    }

    fn next_token(&mut self) -> Result<Token> {
        self.skip_whitespace();

        let start = self.pos;
        match self.current() {
            None => Ok(Token::eof(self.pos)),
            Some(ch) => match ch {
                ',' => self.single(TokenKind::Comma),
                ';' => self.single(TokenKind::Semicolon),
                ':' => self.single(TokenKind::Colon),
                '.' => self.single(TokenKind::Dot),
                '*' => self.single(TokenKind::Star),
                '(' => self.single(TokenKind::OpenParen),
                ')' => self.single(TokenKind::CloseParen),
                '[' => self.single(TokenKind::OpenBracket),
                ']' => self.single(TokenKind::CloseBracket),
                '=' => self.single(TokenKind::Equals),
                '<' => self.comparison_lt(),
                '>' => self.comparison_gt(),
                '!' => return self.not_equals(),
                '\'' | '"' => return self.string(),
                c if c.is_ascii_digit() => return self.number(),
                c if c.is_alphabetic() || c == '_' => self.identifier(),
                _ => Err(QlError::parse(format!("unexpected char: {}", ch), format!("{}", start))),
            },
        }
    }

    fn single(&mut self, kind: TokenKind) -> Result<Token> {
        let start = self.pos;
        let ch = self.current().unwrap();
        self.advance();
        Ok(Token::new(kind, Span::new(start, self.pos), ch.to_string()))
    }

    fn comparison_lt(&mut self) -> Result<Token> {
        let start = self.pos;
        self.advance();
        if self.current() == Some('=') {
            self.advance();
            Ok(Token::new(TokenKind::LessOrEqual, Span::new(start, self.pos), "<="))
        } else if self.current() == Some('>') {
            self.advance();
            Ok(Token::new(TokenKind::NotEquals, Span::new(start, self.pos), "<>"))
        } else {
            Ok(Token::new(TokenKind::LessThan, Span::new(start, self.pos), "<"))
        }
    }

    fn comparison_gt(&mut self) -> Result<Token> {
        let start = self.pos;
        self.advance();
        if self.current() == Some('=') {
            self.advance();
            Ok(Token::new(TokenKind::GreaterOrEqual, Span::new(start, self.pos), ">="))
        } else {
            Ok(Token::new(TokenKind::GreaterThan, Span::new(start, self.pos), ">"))
        }
    }

    fn not_equals(&mut self) -> Result<Token> {
        let start = self.pos;
        self.advance();
        if self.current() == Some('=') {
            self.advance();
            Ok(Token::new(TokenKind::NotEquals, Span::new(start, self.pos), "!="))
        } else {
            Err(QlError::parse("expected '=' after '!'", format!("{}", start)))
        }
    }

    fn string(&mut self) -> Result<Token> {
        let start = self.pos;
        let quote = self.current().unwrap();
        self.advance();
        let mut value = String::new();
        while let Some(ch) = self.current() {
            if ch == quote {
                self.advance();
                return Ok(Token::new(TokenKind::String(value.clone()), Span::new(start, self.pos), value));
            }
            if ch == '\\' {
                self.advance();
                if let Some(escaped) = self.current() {
                    value.push(match escaped {
                        'n' => '\n',
                        't' => '\t',
                        _ => escaped,
                    });
                    self.advance();
                }
            } else {
                value.push(ch);
                self.advance();
            }
        }
        Err(QlError::parse("unterminated string", format!("{}", start)))
    }

    fn number(&mut self) -> Result<Token> {
        let start = self.pos;
        let mut value = String::new();
        let mut is_float = false;
        while let Some(ch) = self.current() {
            if ch.is_ascii_digit() {
                value.push(ch);
                self.advance();
            } else if ch == '.' && !is_float {
                is_float = true;
                value.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        let span = Span::new(start, self.pos);
        if is_float {
            let n: f64 = value.parse().map_err(|_| QlError::parse("invalid float", format!("{}", start)))?;
            Ok(Token::new(TokenKind::Float(n), span, value))
        } else {
            let n: i64 = value.parse().map_err(|_| QlError::parse("invalid integer", format!("{}", start)))?;
            Ok(Token::new(TokenKind::Number(n), span, value))
        }
    }

    fn identifier(&mut self) -> Result<Token> {
        let start = self.pos;
        let mut value = String::new();
        while let Some(ch) = self.current() {
            if ch.is_alphanumeric() || ch == '_' {
                value.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        let span = Span::new(start, self.pos);
        let kind = self.keyword(&value);
        Ok(Token::new(kind, span, value))
    }

    fn keyword(&self, value: &str) -> TokenKind {
        match value.to_uppercase().as_str() {
            "SELECT" => TokenKind::Select,
            "FROM" => TokenKind::From,
            "WHERE" => TokenKind::Where,
            "INSERT" => TokenKind::Insert,
            "INTO" => TokenKind::Into,
            "UPDATE" => TokenKind::Update,
            "DELETE" => TokenKind::Delete,
            "SET" => TokenKind::Set,
            "VALUES" => TokenKind::Values,
            "ORDER" => TokenKind::Order,
            "BY" => TokenKind::By,
            "ASC" => TokenKind::Asc,
            "DESC" => TokenKind::Desc,
            "LIMIT" => TokenKind::Limit,
            "OFFSET" => TokenKind::Offset,
            "AS" => TokenKind::As,
            "AND" => TokenKind::And,
            "OR" => TokenKind::Or,
            "NOT" => TokenKind::Not,
            "BETWEEN" => TokenKind::Between,
            "IN" => TokenKind::In,
            "LIKE" => TokenKind::Like,
            "IS" => TokenKind::Is,
            "NULL" => TokenKind::Null,
            "TRUE" => TokenKind::True,
            "FALSE" => TokenKind::False,
            // Git
            "REBASE" => TokenKind::Rebase,
            "ON" => TokenKind::On,
            "STASH" => TokenKind::Stash,
            "PUSH" => TokenKind::Push,
            "PULL" => TokenKind::Pull,
            "FETCH" => TokenKind::Fetch,
            "FORCE" => TokenKind::Force,
            "PRUNE" => TokenKind::Prune,
            "POP" => TokenKind::Pop,
            "APPLY" => TokenKind::Apply,
            "CHERRY_PICK" | "CHERRYPICK" => TokenKind::CherryPick,
            "MERGE" => TokenKind::Merge,
            "CHECKOUT" => TokenKind::Checkout,
            "RESET" => TokenKind::Reset,
            // Docker Keywords
            "START" => TokenKind::Start,
            "STOP" => TokenKind::Stop,
            "RESTART" => TokenKind::Restart,
            "REMOVE" => TokenKind::Remove,
            "EXEC" => TokenKind::Exec,
            "BUILD" => TokenKind::Build,
            "CREATE" => TokenKind::Create,
            "CONTAINER" => TokenKind::Container,
            "IMAGE" => TokenKind::Image,
            "VOLUME" => TokenKind::Volume,
            "NETWORK" => TokenKind::Network,
            "COMPOSE" => TokenKind::Compose,
            "UP" => TokenKind::Up,
            "DOWN" => TokenKind::Down,
            // Tables
            "COMMITS" => TokenKind::Commits,
            "BRANCHES" => TokenKind::Branches,
            "TAGS" => TokenKind::Tags,
            "DIFF" => TokenKind::Diff,
            "BLAME" => TokenKind::Blame,
            "STATUS" => TokenKind::Status,
            "LOG" => TokenKind::Log,
            "REMOTES" => TokenKind::Remotes,
            "STASHES" => TokenKind::Stashes,
            "FILES" => TokenKind::Files,
            "SYMBOLS" => TokenKind::Symbols,
            "REFERENCES" => TokenKind::References,
            "IMPORTS" => TokenKind::Imports,
            // Docker Tables
            "CONTAINERS" => TokenKind::Containers,
            "IMAGES" => TokenKind::Images,
            "VOLUMES" => TokenKind::Volumes,
            "NETWORKS" => TokenKind::Networks,
            "SERVICES" => TokenKind::Services,
            // Kubernetes Keywords
            "SCALE" => TokenKind::Scale,
            "LOGS" => TokenKind::Logs,
            "DESCRIBE" => TokenKind::Describe,
            "ROLLOUT" => TokenKind::Rollout,
            "UNDO" => TokenKind::Undo,
            "POD" => TokenKind::Pod,
            "DEPLOYMENT" => TokenKind::Deployment,
            "STATEFULSET" => TokenKind::StatefulSet,
            "CONFIGMAP" => TokenKind::ConfigMap,
            "SECRET" => TokenKind::Secret,
            "NAMESPACE" => TokenKind::Namespace,
            "NODE" => TokenKind::Node,
            "INGRESS" => TokenKind::Ingress,
            "JOB" => TokenKind::Job,
            "CRONJOB" => TokenKind::CronJob,
            // Kubernetes Tables
            "PODS" => TokenKind::Pods,
            "DEPLOYMENTS" => TokenKind::Deployments,
            "STATEFULSETS" => TokenKind::StatefulSets,
            "CONFIGMAPS" => TokenKind::ConfigMaps,
            "SECRETS" => TokenKind::Secrets,
            "NAMESPACES" => TokenKind::Namespaces,
            "NODES" => TokenKind::Nodes,
            "INGRESSES" => TokenKind::Ingresses,
            "JOBS" => TokenKind::Jobs,
            "CRONJOBS" => TokenKind::CronJobs,
            // Observability Keywords
            "ACK" => TokenKind::Ack,
            "SILENCE" => TokenKind::Silence,
            "QUERY" => TokenKind::Query,
            "ALERT" => TokenKind::Alert,
            "METRIC" => TokenKind::Metric,
            "TRACE" => TokenKind::Trace,
            "SPAN" => TokenKind::Span,
            "DASHBOARD" => TokenKind::Dashboard,
            "HEALTHCHECK" => TokenKind::HealthCheck,
            // Observability Tables
            "METRICS" => TokenKind::Metrics,
            "TRACES" => TokenKind::Traces,
            "SPANS" => TokenKind::Spans,
            "ALERTS" => TokenKind::Alerts,
            "DASHBOARDS" => TokenKind::Dashboards,
            "HEALTHCHECKS" => TokenKind::HealthChecks,
            // Infrastructure Keywords
            "TERMINATE" => TokenKind::Terminate,
            "SNAPSHOT" => TokenKind::Snapshot,
            "INVALIDATE" => TokenKind::Invalidate,
            "INSTANCE" => TokenKind::Instance,
            "VPC" => TokenKind::Vpc,
            "SUBNET" => TokenKind::Subnet,
            "SECURITYGROUP" => TokenKind::SecurityGroup,
            "LOADBALANCER" => TokenKind::LoadBalancer,
            "STORAGE" => TokenKind::Storage,
            "DNSRECORD" => TokenKind::DnsRecord,
            "CERTIFICATE" => TokenKind::Certificate,
            "DATABASE" => TokenKind::Database,
            "CACHE" => TokenKind::Cache,
            // Infrastructure Tables
            "INSTANCES" => TokenKind::Instances,
            "VPCS" => TokenKind::Vpcs,
            "SUBNETS" => TokenKind::Subnets,
            "SECURITYGROUPS" => TokenKind::SecurityGroups,
            "LOADBALANCERS" => TokenKind::LoadBalancers,
            "DNSRECORDS" => TokenKind::DnsRecords,
            "CERTIFICATES" => TokenKind::Certificates,
            "DATABASES" => TokenKind::Databases,
            "CACHES" => TokenKind::Caches,
            // Additional keywords for new operations
            "TO" => TokenKind::To,
            "TAIL" => TokenKind::Tail,
            "FOLLOW" => TokenKind::Follow,
            "MESSAGE" => TokenKind::Message,
            "PATTERN" => TokenKind::Pattern,
            "SEVERITY" => TokenKind::Severity,
            "WHEN" => TokenKind::When,
            "FOR" => TokenKind::For,
            "DURATION" => TokenKind::Duration,
            "REVISION" => TokenKind::Revision,
            "FILE" => TokenKind::File,
            "OF" => TokenKind::Of,
            "WITH" => TokenKind::With,
            _ => TokenKind::Identifier(value.to_string()),
        }
    }

    fn current(&self) -> Option<char> {
        self.input.get(self.pos).copied()
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current() {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_select() {
        let mut lexer = Lexer::new("SELECT * FROM commits");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens.len(), 5); // SELECT, *, FROM, commits, EOF
        assert_eq!(tokens[0].kind, TokenKind::Select);
        assert_eq!(tokens[1].kind, TokenKind::Star);
        assert_eq!(tokens[2].kind, TokenKind::From);
        assert_eq!(tokens[3].kind, TokenKind::Commits);
        assert_eq!(tokens[4].kind, TokenKind::Eof);
    }

    #[test]
    fn test_where_clause() {
        let mut lexer = Lexer::new("WHERE author = 'elvis'");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Where);
        assert!(matches!(tokens[1].kind, TokenKind::Identifier(_)));
        assert_eq!(tokens[2].kind, TokenKind::Equals);
        assert!(matches!(tokens[3].kind, TokenKind::String(ref s) if s == "elvis"));
    }

    #[test]
    fn test_comparison_operators() {
        let mut lexer = Lexer::new("< > <= >= != <>");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::LessThan);
        assert_eq!(tokens[1].kind, TokenKind::GreaterThan);
        assert_eq!(tokens[2].kind, TokenKind::LessOrEqual);
        assert_eq!(tokens[3].kind, TokenKind::GreaterOrEqual);
        assert_eq!(tokens[4].kind, TokenKind::NotEquals);
        assert_eq!(tokens[5].kind, TokenKind::NotEquals);
    }

    #[test]
    fn test_numbers() {
        let mut lexer = Lexer::new("42 3.14");
        let tokens = lexer.tokenize().unwrap();

        assert!(matches!(tokens[0].kind, TokenKind::Number(42)));
        assert!(matches!(tokens[1].kind, TokenKind::Float(f) if (f - 3.14).abs() < 0.001));
    }

    #[test]
    fn test_git_keywords() {
        let mut lexer = Lexer::new("REBASE feature ON main");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Rebase);
        assert!(matches!(tokens[1].kind, TokenKind::Identifier(_)));
        assert_eq!(tokens[2].kind, TokenKind::On);
        assert!(matches!(tokens[3].kind, TokenKind::Identifier(_)));
    }

    #[test]
    fn test_string_escapes() {
        let mut lexer = Lexer::new(r#"'hello\nworld'"#);
        let tokens = lexer.tokenize().unwrap();

        assert!(matches!(&tokens[0].kind, TokenKind::String(s) if s == "hello\nworld"));
    }

    #[test]
    fn test_push_pull_fetch_keywords() {
        let mut lexer = Lexer::new("PUSH PULL FETCH FORCE PRUNE");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Push);
        assert_eq!(tokens[1].kind, TokenKind::Pull);
        assert_eq!(tokens[2].kind, TokenKind::Fetch);
        assert_eq!(tokens[3].kind, TokenKind::Force);
        assert_eq!(tokens[4].kind, TokenKind::Prune);
    }

    #[test]
    fn test_boolean_keywords() {
        let mut lexer = Lexer::new("TRUE FALSE NULL");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::True);
        assert_eq!(tokens[1].kind, TokenKind::False);
        assert_eq!(tokens[2].kind, TokenKind::Null);
    }

    #[test]
    fn test_logical_operators() {
        let mut lexer = Lexer::new("AND OR NOT");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::And);
        assert_eq!(tokens[1].kind, TokenKind::Or);
        assert_eq!(tokens[2].kind, TokenKind::Not);
    }

    #[test]
    fn test_delimiters() {
        let mut lexer = Lexer::new("( ) [ ] , ; : .");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::OpenParen);
        assert_eq!(tokens[1].kind, TokenKind::CloseParen);
        assert_eq!(tokens[2].kind, TokenKind::OpenBracket);
        assert_eq!(tokens[3].kind, TokenKind::CloseBracket);
        assert_eq!(tokens[4].kind, TokenKind::Comma);
        assert_eq!(tokens[5].kind, TokenKind::Semicolon);
        assert_eq!(tokens[6].kind, TokenKind::Colon);
        assert_eq!(tokens[7].kind, TokenKind::Dot);
    }

    #[test]
    fn test_table_keywords() {
        let mut lexer = Lexer::new("COMMITS BRANCHES TAGS DIFF BLAME STATUS REMOTES STASHES FILES");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Commits);
        assert_eq!(tokens[1].kind, TokenKind::Branches);
        assert_eq!(tokens[2].kind, TokenKind::Tags);
        assert_eq!(tokens[3].kind, TokenKind::Diff);
        assert_eq!(tokens[4].kind, TokenKind::Blame);
        assert_eq!(tokens[5].kind, TokenKind::Status);
        assert_eq!(tokens[6].kind, TokenKind::Remotes);
        assert_eq!(tokens[7].kind, TokenKind::Stashes);
        assert_eq!(tokens[8].kind, TokenKind::Files);
    }

    #[test]
    fn test_fql_table_keywords() {
        let mut lexer = Lexer::new("SYMBOLS REFERENCES IMPORTS");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Symbols);
        assert_eq!(tokens[1].kind, TokenKind::References);
        assert_eq!(tokens[2].kind, TokenKind::Imports);
    }

    #[test]
    fn test_double_quoted_string() {
        let mut lexer = Lexer::new("\"hello world\"");
        let tokens = lexer.tokenize().unwrap();

        assert!(matches!(&tokens[0].kind, TokenKind::String(s) if s == "hello world"));
    }

    #[test]
    fn test_empty_string() {
        let mut lexer = Lexer::new("''");
        let tokens = lexer.tokenize().unwrap();

        assert!(matches!(&tokens[0].kind, TokenKind::String(s) if s.is_empty()));
    }

    #[test]
    fn test_identifier_with_underscore() {
        let mut lexer = Lexer::new("my_column _private");
        let tokens = lexer.tokenize().unwrap();

        assert!(matches!(&tokens[0].kind, TokenKind::Identifier(s) if s == "my_column"));
        assert!(matches!(&tokens[1].kind, TokenKind::Identifier(s) if s == "_private"));
    }

    #[test]
    fn test_case_insensitive_keywords() {
        let mut lexer = Lexer::new("select FROM where");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Select);
        assert_eq!(tokens[1].kind, TokenKind::From);
        assert_eq!(tokens[2].kind, TokenKind::Where);
    }

    #[test]
    fn test_float_number() {
        let mut lexer = Lexer::new("123.456");
        let tokens = lexer.tokenize().unwrap();

        assert!(matches!(tokens[0].kind, TokenKind::Float(f) if (f - 123.456).abs() < 0.001));
    }

    #[test]
    fn test_order_by_keywords() {
        let mut lexer = Lexer::new("ORDER BY ASC DESC");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Order);
        assert_eq!(tokens[1].kind, TokenKind::By);
        assert_eq!(tokens[2].kind, TokenKind::Asc);
        assert_eq!(tokens[3].kind, TokenKind::Desc);
    }

    #[test]
    fn test_limit_offset() {
        let mut lexer = Lexer::new("LIMIT 10 OFFSET 5");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Limit);
        assert!(matches!(tokens[1].kind, TokenKind::Number(10)));
        assert_eq!(tokens[2].kind, TokenKind::Offset);
        assert!(matches!(tokens[3].kind, TokenKind::Number(5)));
    }

    #[test]
    fn test_like_in_between() {
        let mut lexer = Lexer::new("LIKE IN BETWEEN IS");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Like);
        assert_eq!(tokens[1].kind, TokenKind::In);
        assert_eq!(tokens[2].kind, TokenKind::Between);
        assert_eq!(tokens[3].kind, TokenKind::Is);
    }

    #[test]
    fn test_error_unexpected_char() {
        let mut lexer = Lexer::new("SELECT @ FROM");
        let result = lexer.tokenize();
        assert!(result.is_err());
    }

    #[test]
    fn test_error_incomplete_not_equals() {
        let mut lexer = Lexer::new("!");
        let result = lexer.tokenize();
        assert!(result.is_err());
    }
}
