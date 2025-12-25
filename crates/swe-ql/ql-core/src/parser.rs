//! Parser - builds AST from tokens

use crate::{Token, TokenKind, Statement, SelectStatement, Column, Expression, Value, OrderByColumn, QualifiedTable};
use crate::{PushStatement, PullStatement, FetchStatement, RebaseStatement, MergeStatement, CheckoutStatement};
use crate::{StashStatement, StashOperation, CherryPickStatement};
// Docker imports
use crate::{StartContainerStatement, StopContainerStatement, RestartContainerStatement, RemoveContainerStatement};
use crate::{ExecContainerStatement, PullImageStatement, RemoveImageStatement, BuildImageStatement};
use crate::{CreateVolumeStatement, RemoveVolumeStatement, CreateNetworkStatement, RemoveNetworkStatement};
use crate::{ComposeUpStatement, ComposeDownStatement, ComposeRestartStatement};
// Kubernetes imports
use crate::{ApplyResourceStatement, DeleteResourceStatement, ScaleDeploymentStatement, RestartDeploymentStatement};
use crate::{GetPodLogsStatement, ExecPodStatement, DescribeResourceStatement, RolloutUndoStatement};
// Observability imports
use crate::{CreateAlertStatement, AckAlertStatement, SilenceAlertStatement, QueryMetricsStatement};
// Infrastructure imports
use crate::{StartInstanceStatement, StopInstanceStatement, TerminateInstanceStatement};
use crate::{CreateSnapshotStatement, ScaleDatabaseStatement, InvalidateCacheStatement};
use ql_api::{QlError, Result};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn parse(&mut self) -> Result<Statement> {
        let stmt = self.parse_statement()?;
        if !self.is_eof() && !self.check(&TokenKind::Semicolon) {
            return Err(QlError::parse("unexpected token", format!("{}", self.pos)));
        }
        Ok(stmt)
    }

    fn parse_statement(&mut self) -> Result<Statement> {
        match self.current_kind() {
            TokenKind::Select => self.parse_select(),
            TokenKind::Rebase => self.parse_rebase(),
            TokenKind::Stash => self.parse_stash(),
            TokenKind::CherryPick => self.parse_cherry_pick(),
            TokenKind::Merge => self.parse_merge(),
            TokenKind::Checkout => self.parse_checkout(),
            TokenKind::Push => self.parse_push(),
            TokenKind::Pull => self.parse_pull(),
            TokenKind::Fetch => self.parse_fetch(),
            // Docker operations
            TokenKind::Start => self.parse_start(),
            TokenKind::Stop => self.parse_stop(),
            TokenKind::Restart => self.parse_restart(),
            TokenKind::Remove => self.parse_remove(),
            TokenKind::Exec => self.parse_exec(),
            TokenKind::Build => self.parse_build_image(),
            TokenKind::Create => self.parse_create(),
            TokenKind::Compose => self.parse_compose(),
            // Kubernetes operations
            TokenKind::Apply => self.parse_apply_resource(),
            TokenKind::Delete => self.parse_delete_resource(),
            TokenKind::Scale => self.parse_scale(),
            TokenKind::Logs => self.parse_logs(),
            TokenKind::Describe => self.parse_describe(),
            TokenKind::Rollout => self.parse_rollout(),
            // Observability operations
            TokenKind::Ack => self.parse_ack_alert(),
            TokenKind::Silence => self.parse_silence_alert(),
            TokenKind::Query => self.parse_query_metrics(),
            // Infrastructure operations
            TokenKind::Terminate => self.parse_terminate_instance(),
            TokenKind::Snapshot => self.parse_create_snapshot(),
            TokenKind::Invalidate => self.parse_invalidate_cache(),
            _ => Err(QlError::parse(format!("unexpected: {:?}", self.current_kind()), format!("{}", self.pos))),
        }
    }

    fn parse_select(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Select)?;
        let columns = self.parse_columns()?;
        self.expect(&TokenKind::From)?;
        let qualified = self.parse_qualified_table_name()?;

        let where_clause = if self.check(&TokenKind::Where) {
            self.advance();
            Some(self.parse_expression()?)
        } else {
            None
        };

        let order_by = if self.check(&TokenKind::Order) {
            Some(self.parse_order_by()?)
        } else {
            None
        };

        let limit = if self.check(&TokenKind::Limit) {
            self.advance();
            Some(self.parse_number()? as usize)
        } else {
            None
        };

        let offset = if self.check(&TokenKind::Offset) {
            self.advance();
            Some(self.parse_number()? as usize)
        } else {
            None
        };

        Ok(Statement::Select(SelectStatement {
            columns,
            schema: qualified.schema,
            table: qualified.table,
            where_clause,
            order_by,
            limit,
            offset,
        }))
    }

    fn parse_columns(&mut self) -> Result<Vec<Column>> {
        let mut cols = Vec::new();
        loop {
            if self.check(&TokenKind::Star) {
                self.advance();
                cols.push(Column::Star);
            } else if let Some(name) = self.try_parse_column_name() {
                cols.push(Column::Named(name));
            } else {
                break;
            }
            if !self.check(&TokenKind::Comma) {
                break;
            }
            self.advance();
        }
        Ok(cols)
    }

    /// Try to parse a column name (identifier or keyword that can be a column)
    fn try_parse_column_name(&mut self) -> Option<String> {
        let name = match self.current_kind() {
            TokenKind::Identifier(s) => Some(s.clone()),
            // Keywords that can also be column names
            TokenKind::Message => Some("message".to_string()),
            TokenKind::Status => Some("status".to_string()),
            TokenKind::Namespace => Some("namespace".to_string()),
            TokenKind::Log => Some("log".to_string()),
            TokenKind::File => Some("file".to_string()),
            TokenKind::Alert => Some("alert".to_string()),
            TokenKind::Instance => Some("instance".to_string()),
            TokenKind::Database => Some("database".to_string()),
            TokenKind::Storage => Some("storage".to_string()),
            TokenKind::Cache => Some("cache".to_string()),
            _ => None,
        };
        if name.is_some() {
            self.advance();
        }
        name
    }

    /// Parse a bare table name (without schema qualifier)
    #[allow(dead_code)]
    fn parse_table_name(&mut self) -> Result<String> {
        let name = match self.current_kind().clone() {
            TokenKind::Commits => "commits".to_string(),
            TokenKind::Branches => "branches".to_string(),
            TokenKind::Tags => "tags".to_string(),
            TokenKind::Diff => "diff".to_string(),
            TokenKind::Blame => "blame".to_string(),
            TokenKind::Status => "status".to_string(),
            TokenKind::Remotes => "remotes".to_string(),
            TokenKind::Stashes => "stashes".to_string(),
            TokenKind::Files => "files".to_string(),
            TokenKind::Symbols => "symbols".to_string(),
            TokenKind::References => "references".to_string(),
            TokenKind::Imports => "imports".to_string(),
            // Docker tables
            TokenKind::Containers => "containers".to_string(),
            TokenKind::Images => "images".to_string(),
            TokenKind::Volumes => "volumes".to_string(),
            TokenKind::Networks => "networks".to_string(),
            TokenKind::Services => "services".to_string(),
            // Kubernetes tables
            TokenKind::Pods => "pods".to_string(),
            TokenKind::Deployments => "deployments".to_string(),
            TokenKind::StatefulSets => "statefulsets".to_string(),
            TokenKind::ConfigMaps => "configmaps".to_string(),
            TokenKind::Secrets => "secrets".to_string(),
            TokenKind::Namespaces => "namespaces".to_string(),
            TokenKind::Nodes => "nodes".to_string(),
            TokenKind::Ingresses => "ingresses".to_string(),
            TokenKind::Jobs => "jobs".to_string(),
            TokenKind::CronJobs => "cronjobs".to_string(),
            // Observability tables
            TokenKind::Metrics => "metrics".to_string(),
            TokenKind::Logs => "logs".to_string(),
            TokenKind::Traces => "traces".to_string(),
            TokenKind::Spans => "spans".to_string(),
            TokenKind::Alerts => "alerts".to_string(),
            TokenKind::Dashboards => "dashboards".to_string(),
            TokenKind::HealthChecks => "health_checks".to_string(),
            // Infrastructure tables
            TokenKind::Instances => "instances".to_string(),
            TokenKind::Vpcs => "vpcs".to_string(),
            TokenKind::Subnets => "subnets".to_string(),
            TokenKind::SecurityGroups => "security_groups".to_string(),
            TokenKind::LoadBalancers => "load_balancers".to_string(),
            TokenKind::DnsRecords => "dns_records".to_string(),
            TokenKind::Certificates => "certificates".to_string(),
            TokenKind::Databases => "databases".to_string(),
            TokenKind::Caches => "caches".to_string(),
            TokenKind::Storage => "storage".to_string(),
            TokenKind::Identifier(s) => { self.advance(); return Ok(s); },
            _ => return Err(QlError::UnknownTable(format!("{:?}", self.current_kind()))),
        };
        self.advance();
        Ok(name)
    }

    /// Parse a qualified table name supporting schema.table notation
    ///
    /// Supports:
    /// - `pods` (bare table)
    /// - `kql.pods` (prefix qualified)
    /// - `kubernetes.pods` (domain qualified)
    fn parse_qualified_table_name(&mut self) -> Result<QualifiedTable> {
        // First, try to get the first identifier (could be schema or table)
        let first = self.parse_identifier_or_table_keyword()?;

        // Check for dot separator
        if self.check(&TokenKind::Dot) {
            self.advance(); // consume dot
            let table = self.parse_identifier_or_table_keyword()?;
            Ok(QualifiedTable {
                schema: Some(first),
                table,
            })
        } else {
            // Bare table name
            Ok(QualifiedTable {
                schema: None,
                table: first,
            })
        }
    }

    /// Parse an identifier or table keyword token as a string
    fn parse_identifier_or_table_keyword(&mut self) -> Result<String> {
        let name = match self.current_kind().clone() {
            TokenKind::Identifier(s) => s,
            // Git tables
            TokenKind::Commits => "commits".to_string(),
            TokenKind::Branches => "branches".to_string(),
            TokenKind::Tags => "tags".to_string(),
            TokenKind::Diff => "diff".to_string(),
            TokenKind::Blame => "blame".to_string(),
            TokenKind::Status => "status".to_string(),
            TokenKind::Remotes => "remotes".to_string(),
            TokenKind::Stashes => "stashes".to_string(),
            TokenKind::Files => "files".to_string(),
            TokenKind::Symbols => "symbols".to_string(),
            TokenKind::References => "references".to_string(),
            TokenKind::Imports => "imports".to_string(),
            // Docker tables
            TokenKind::Containers => "containers".to_string(),
            TokenKind::Images => "images".to_string(),
            TokenKind::Volumes => "volumes".to_string(),
            TokenKind::Networks => "networks".to_string(),
            TokenKind::Services => "services".to_string(),
            // Kubernetes tables
            TokenKind::Pods => "pods".to_string(),
            TokenKind::Deployments => "deployments".to_string(),
            TokenKind::StatefulSets => "statefulsets".to_string(),
            TokenKind::ConfigMaps => "configmaps".to_string(),
            TokenKind::Secrets => "secrets".to_string(),
            TokenKind::Namespaces => "namespaces".to_string(),
            TokenKind::Nodes => "nodes".to_string(),
            TokenKind::Ingresses => "ingresses".to_string(),
            TokenKind::Jobs => "jobs".to_string(),
            TokenKind::CronJobs => "cronjobs".to_string(),
            // Observability tables
            TokenKind::Metrics => "metrics".to_string(),
            TokenKind::Logs => "logs".to_string(),
            TokenKind::Traces => "traces".to_string(),
            TokenKind::Spans => "spans".to_string(),
            TokenKind::Alerts => "alerts".to_string(),
            TokenKind::Dashboards => "dashboards".to_string(),
            TokenKind::HealthChecks => "health_checks".to_string(),
            // Infrastructure tables
            TokenKind::Instances => "instances".to_string(),
            TokenKind::Vpcs => "vpcs".to_string(),
            TokenKind::Subnets => "subnets".to_string(),
            TokenKind::SecurityGroups => "security_groups".to_string(),
            TokenKind::LoadBalancers => "load_balancers".to_string(),
            TokenKind::DnsRecords => "dns_records".to_string(),
            TokenKind::Certificates => "certificates".to_string(),
            TokenKind::Databases => "databases".to_string(),
            TokenKind::Caches => "caches".to_string(),
            TokenKind::Storage => "storage".to_string(),
            _ => return Err(QlError::parse("expected table name or identifier", format!("{}", self.pos))),
        };
        self.advance();
        Ok(name)
    }

    fn parse_expression(&mut self) -> Result<Expression> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expression> {
        let mut left = self.parse_and()?;
        while self.check(&TokenKind::Or) {
            self.advance();
            let right = self.parse_and()?;
            left = Expression::Binary {
                left: Box::new(left),
                op: crate::BinaryOp::Or,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expression> {
        let mut left = self.parse_comparison()?;
        while self.check(&TokenKind::And) {
            self.advance();
            let right = self.parse_comparison()?;
            left = Expression::Binary {
                left: Box::new(left),
                op: crate::BinaryOp::And,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expression> {
        let left = self.parse_primary()?;

        let op = match self.current_kind() {
            TokenKind::Equals => { self.advance(); Some(crate::CompareOp::Eq) }
            TokenKind::NotEquals => { self.advance(); Some(crate::CompareOp::Ne) }
            TokenKind::LessThan => { self.advance(); Some(crate::CompareOp::Lt) }
            TokenKind::GreaterThan => { self.advance(); Some(crate::CompareOp::Gt) }
            TokenKind::LessOrEqual => { self.advance(); Some(crate::CompareOp::Le) }
            TokenKind::GreaterOrEqual => { self.advance(); Some(crate::CompareOp::Ge) }
            TokenKind::Like => {
                self.advance();
                let TokenKind::String(pattern) = self.current_kind().clone() else {
                    return Err(QlError::parse("expected string after LIKE", format!("{}", self.pos)));
                };
                self.advance();
                return Ok(Expression::Like { expr: Box::new(left), pattern });
            }
            _ => None,
        };

        if let Some(op) = op {
            let right = self.parse_primary()?;
            Ok(Expression::Comparison { left: Box::new(left), op, right: Box::new(right) })
        } else {
            Ok(left)
        }
    }

    fn parse_primary(&mut self) -> Result<Expression> {
        match self.current_kind().clone() {
            TokenKind::String(s) => { self.advance(); Ok(Expression::Literal(Value::String(s))) }
            TokenKind::Number(n) => { self.advance(); Ok(Expression::Literal(Value::Number(n))) }
            TokenKind::Float(f) => { self.advance(); Ok(Expression::Literal(Value::Float(f))) }
            TokenKind::True => { self.advance(); Ok(Expression::Literal(Value::Boolean(true))) }
            TokenKind::False => { self.advance(); Ok(Expression::Literal(Value::Boolean(false))) }
            TokenKind::Null => { self.advance(); Ok(Expression::Literal(Value::Null)) }
            TokenKind::Identifier(name) => { self.advance(); Ok(Expression::Column(name)) }
            // Keywords that can also be column names in expressions
            TokenKind::Message => { self.advance(); Ok(Expression::Column("message".to_string())) }
            TokenKind::Status => { self.advance(); Ok(Expression::Column("status".to_string())) }
            TokenKind::Namespace => { self.advance(); Ok(Expression::Column("namespace".to_string())) }
            TokenKind::Log => { self.advance(); Ok(Expression::Column("log".to_string())) }
            TokenKind::File => { self.advance(); Ok(Expression::Column("file".to_string())) }
            _ => Err(QlError::parse("unexpected in expression", format!("{}", self.pos))),
        }
    }

    fn parse_order_by(&mut self) -> Result<Vec<OrderByColumn>> {
        self.expect(&TokenKind::Order)?;
        self.expect(&TokenKind::By)?;
        let mut cols = Vec::new();
        loop {
            let name = self.parse_identifier()?;
            let desc = if self.check(&TokenKind::Desc) {
                self.advance();
                true
            } else if self.check(&TokenKind::Asc) {
                self.advance();
                false
            } else {
                false
            };
            cols.push(OrderByColumn { name, desc });
            if !self.check(&TokenKind::Comma) { break; }
            self.advance();
        }
        Ok(cols)
    }

    // Git operations

    fn parse_rebase(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Rebase)?;
        let branch = self.parse_identifier()?;
        self.expect(&TokenKind::On)?;
        let onto = self.parse_identifier()?;
        Ok(Statement::Rebase(RebaseStatement { branch, onto }))
    }

    fn parse_stash(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Stash)?;
        let operation = match self.current_kind() {
            TokenKind::Push => {
                self.advance();
                let message = if let TokenKind::String(s) = self.current_kind().clone() {
                    self.advance();
                    Some(s)
                } else { None };
                StashOperation::Push { message }
            }
            TokenKind::Pop => {
                self.advance();
                let index = self.try_parse_number().map(|n| n as usize);
                StashOperation::Pop { index }
            }
            TokenKind::Apply => {
                self.advance();
                let index = self.try_parse_number().map(|n| n as usize);
                StashOperation::Apply { index }
            }
            _ => StashOperation::List,
        };
        Ok(Statement::Stash(StashStatement { operation }))
    }

    fn parse_cherry_pick(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::CherryPick)?;
        let mut commits = Vec::new();
        loop {
            commits.push(self.parse_identifier()?);
            if !self.check(&TokenKind::Comma) { break; }
            self.advance();
        }
        Ok(Statement::CherryPick(CherryPickStatement { commits }))
    }

    fn parse_merge(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Merge)?;
        let branch = self.parse_identifier()?;
        Ok(Statement::Merge(MergeStatement { branch }))
    }

    fn parse_checkout(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Checkout)?;
        let target = self.parse_identifier()?;
        Ok(Statement::Checkout(CheckoutStatement { target }))
    }

    fn parse_push(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Push)?;
        let force = if self.check(&TokenKind::Force) { self.advance(); true } else { false };
        let remote = self.try_parse_identifier();
        let branch = if remote.is_some() { self.try_parse_identifier() } else { None };
        Ok(Statement::Push(PushStatement { remote, branch, force }))
    }

    fn parse_pull(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Pull)?;
        // Check if this is PULL IMAGE (Docker) or PULL remote branch (Git)
        if self.check(&TokenKind::Image) {
            self.advance();
            let name = self.parse_identifier_or_string()?;
            return Ok(Statement::PullImage(PullImageStatement { name }));
        }
        let rebase = if self.check(&TokenKind::Rebase) { self.advance(); true } else { false };
        let remote = self.try_parse_identifier();
        let branch = if remote.is_some() { self.try_parse_identifier() } else { None };
        Ok(Statement::Pull(PullStatement { remote, branch, rebase }))
    }

    fn parse_fetch(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Fetch)?;
        let prune = if self.check(&TokenKind::Prune) { self.advance(); true } else { false };
        let remote = self.try_parse_identifier();
        Ok(Statement::Fetch(FetchStatement { remote, prune }))
    }

    // Docker and Infrastructure operations

    fn parse_start(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Start)?;
        match self.current_kind() {
            TokenKind::Container => {
                self.advance();
                let name = self.parse_identifier()?;
                Ok(Statement::StartContainer(StartContainerStatement { name }))
            }
            TokenKind::Instance => {
                self.advance();
                let instance_id = self.parse_identifier_or_string()?;
                Ok(Statement::StartInstance(StartInstanceStatement { instance_id }))
            }
            _ => Err(QlError::parse("expected CONTAINER or INSTANCE after START", format!("{}", self.pos))),
        }
    }

    fn parse_stop(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Stop)?;
        match self.current_kind() {
            TokenKind::Container => {
                self.advance();
                let name = self.parse_identifier()?;
                Ok(Statement::StopContainer(StopContainerStatement { name }))
            }
            TokenKind::Instance => {
                self.advance();
                let instance_id = self.parse_identifier_or_string()?;
                Ok(Statement::StopInstance(StopInstanceStatement { instance_id }))
            }
            _ => Err(QlError::parse("expected CONTAINER or INSTANCE after STOP", format!("{}", self.pos))),
        }
    }

    fn parse_restart(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Restart)?;
        match self.current_kind() {
            TokenKind::Container => {
                self.advance();
                let name = self.parse_identifier()?;
                Ok(Statement::RestartContainer(RestartContainerStatement { name }))
            }
            TokenKind::Deployment => {
                // RESTART DEPLOYMENT myapp [IN NAMESPACE ns]
                self.advance();
                let name = self.parse_identifier()?;
                let namespace = self.parse_optional_namespace()?;
                Ok(Statement::RestartDeployment(RestartDeploymentStatement { name, namespace }))
            }
            _ => Err(QlError::parse("expected CONTAINER or DEPLOYMENT after RESTART", format!("{}", self.pos))),
        }
    }

    fn parse_remove(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Remove)?;
        match self.current_kind() {
            TokenKind::Container => {
                self.advance();
                let name = self.parse_identifier()?;
                let force = self.check(&TokenKind::Force);
                if force { self.advance(); }
                Ok(Statement::RemoveContainer(RemoveContainerStatement { name, force }))
            }
            TokenKind::Image => {
                self.advance();
                let name = self.parse_identifier_or_string()?;
                Ok(Statement::RemoveImage(RemoveImageStatement { name }))
            }
            TokenKind::Volume => {
                self.advance();
                let name = self.parse_identifier()?;
                Ok(Statement::RemoveVolume(RemoveVolumeStatement { name }))
            }
            TokenKind::Network => {
                self.advance();
                let name = self.parse_identifier()?;
                Ok(Statement::RemoveNetwork(RemoveNetworkStatement { name }))
            }
            _ => Err(QlError::parse("expected CONTAINER, IMAGE, VOLUME, or NETWORK after REMOVE", format!("{}", self.pos))),
        }
    }

    fn parse_exec(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Exec)?;
        match self.current_kind() {
            TokenKind::Container => {
                self.advance();
                let name = self.parse_identifier()?;
                let command = self.parse_string()?;
                Ok(Statement::ExecContainer(ExecContainerStatement { name, command }))
            }
            TokenKind::Pod => {
                // EXEC POD mypod 'command' [IN NAMESPACE ns] [CONTAINER c]
                self.advance();
                let name = self.parse_identifier()?;
                let command = self.parse_string()?;
                let namespace = self.parse_optional_namespace()?;
                let container = if self.check(&TokenKind::Container) {
                    self.advance();
                    Some(self.parse_identifier()?)
                } else {
                    None
                };
                Ok(Statement::ExecPod(ExecPodStatement { name, namespace, container, command }))
            }
            _ => Err(QlError::parse("expected CONTAINER or POD after EXEC", format!("{}", self.pos))),
        }
    }

    fn parse_build_image(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Build)?;
        self.expect(&TokenKind::Image)?;
        let tag = self.parse_identifier_or_string()?;
        self.expect(&TokenKind::From)?;
        let dockerfile = self.parse_identifier_or_string()?;
        Ok(Statement::BuildImage(BuildImageStatement { tag, dockerfile }))
    }

    fn parse_create(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Create)?;
        match self.current_kind() {
            TokenKind::Volume => {
                self.advance();
                let name = self.parse_identifier()?;
                Ok(Statement::CreateVolume(CreateVolumeStatement { name }))
            }
            TokenKind::Network => {
                self.advance();
                let name = self.parse_identifier()?;
                let driver = if self.check(&TokenKind::Identifier("DRIVER".to_string())) {
                    self.advance();
                    Some(self.parse_identifier()?)
                } else {
                    None
                };
                Ok(Statement::CreateNetwork(CreateNetworkStatement { name, driver }))
            }
            TokenKind::Alert => {
                // CREATE ALERT name WHEN condition SEVERITY level [MESSAGE 'msg']
                self.advance();
                let name = self.parse_identifier()?;
                self.expect(&TokenKind::When)?;
                let condition = self.parse_string()?;
                self.expect(&TokenKind::Severity)?;
                let severity = self.parse_identifier()?;
                let message = if self.check(&TokenKind::Message) {
                    self.advance();
                    Some(self.parse_string()?)
                } else {
                    None
                };
                Ok(Statement::CreateAlert(CreateAlertStatement { name, condition, severity, message }))
            }
            TokenKind::Snapshot => {
                // CREATE SNAPSHOT OF volume_id [MESSAGE 'description']
                self.advance();
                self.expect(&TokenKind::Of)?;
                let volume_id = self.parse_identifier_or_string()?;
                let description = if self.check(&TokenKind::Message) {
                    self.advance();
                    Some(self.parse_string()?)
                } else {
                    None
                };
                Ok(Statement::CreateSnapshot(CreateSnapshotStatement { volume_id, description }))
            }
            _ => Err(QlError::parse("expected VOLUME, NETWORK, ALERT, or SNAPSHOT after CREATE", format!("{}", self.pos))),
        }
    }

    fn parse_compose(&mut self) -> Result<Statement> {
        self.expect(&TokenKind::Compose)?;
        match self.current_kind() {
            TokenKind::Up => {
                self.advance();
                let file = self.parse_identifier_or_string()?;
                Ok(Statement::ComposeUp(ComposeUpStatement { file, detach: true }))
            }
            TokenKind::Down => {
                self.advance();
                let file = self.parse_identifier_or_string()?;
                Ok(Statement::ComposeDown(ComposeDownStatement { file }))
            }
            TokenKind::Restart => {
                self.advance();
                let service = self.try_parse_identifier();
                Ok(Statement::ComposeRestart(ComposeRestartStatement { file: None, service }))
            }
            _ => Err(QlError::parse("expected UP, DOWN, or RESTART after COMPOSE", format!("{}", self.pos))),
        }
    }

    // Kubernetes operations

    fn parse_apply_resource(&mut self) -> Result<Statement> {
        // APPLY FILE 'manifest.yaml' [IN NAMESPACE ns]
        self.expect(&TokenKind::Apply)?;
        self.expect(&TokenKind::File)?;
        let file = self.parse_string()?;
        let namespace = self.parse_optional_namespace()?;
        Ok(Statement::ApplyResource(ApplyResourceStatement { file, namespace }))
    }

    fn parse_delete_resource(&mut self) -> Result<Statement> {
        // DELETE POD/DEPLOYMENT/etc name [IN NAMESPACE ns]
        self.expect(&TokenKind::Delete)?;
        let kind = self.parse_resource_kind()?;
        let name = self.parse_identifier()?;
        let namespace = self.parse_optional_namespace()?;
        Ok(Statement::DeleteResource(DeleteResourceStatement { kind, name, namespace }))
    }

    fn parse_scale(&mut self) -> Result<Statement> {
        // SCALE DEPLOYMENT name TO replicas [IN NAMESPACE ns]
        // SCALE DATABASE db_id TO 'new_size'
        self.expect(&TokenKind::Scale)?;
        match self.current_kind() {
            TokenKind::Deployment => {
                self.advance();
                let name = self.parse_identifier()?;
                self.expect(&TokenKind::To)?;
                let replicas = self.parse_number()? as usize;
                let namespace = self.parse_optional_namespace()?;
                Ok(Statement::ScaleDeployment(ScaleDeploymentStatement { name, replicas, namespace }))
            }
            TokenKind::Database => {
                self.advance();
                let database_id = self.parse_identifier_or_string()?;
                self.expect(&TokenKind::To)?;
                let new_size = self.parse_string()?;
                Ok(Statement::ScaleDatabase(ScaleDatabaseStatement { database_id, new_size }))
            }
            _ => Err(QlError::parse("expected DEPLOYMENT or DATABASE after SCALE", format!("{}", self.pos))),
        }
    }

    fn parse_logs(&mut self) -> Result<Statement> {
        // LOGS POD name [IN NAMESPACE ns] [CONTAINER c] [TAIL n] [FOLLOW]
        self.expect(&TokenKind::Logs)?;
        self.expect(&TokenKind::Pod)?;
        let name = self.parse_identifier()?;
        let namespace = self.parse_optional_namespace()?;
        let container = if self.check(&TokenKind::Container) {
            self.advance();
            Some(self.parse_identifier()?)
        } else {
            None
        };
        let tail = if self.check(&TokenKind::Tail) {
            self.advance();
            Some(self.parse_number()? as usize)
        } else {
            None
        };
        let follow = self.check(&TokenKind::Follow);
        if follow { self.advance(); }
        Ok(Statement::GetPodLogs(GetPodLogsStatement { name, namespace, container, tail, follow }))
    }

    fn parse_describe(&mut self) -> Result<Statement> {
        // DESCRIBE POD/DEPLOYMENT/etc name [IN NAMESPACE ns]
        self.expect(&TokenKind::Describe)?;
        let kind = self.parse_resource_kind()?;
        let name = self.parse_identifier()?;
        let namespace = self.parse_optional_namespace()?;
        Ok(Statement::DescribeResource(DescribeResourceStatement { kind, name, namespace }))
    }

    fn parse_rollout(&mut self) -> Result<Statement> {
        // ROLLOUT UNDO DEPLOYMENT name [IN NAMESPACE ns] [TO REVISION n]
        self.expect(&TokenKind::Rollout)?;
        self.expect(&TokenKind::Undo)?;
        self.expect(&TokenKind::Deployment)?;
        let name = self.parse_identifier()?;
        let namespace = self.parse_optional_namespace()?;
        let revision = if self.check(&TokenKind::To) {
            self.advance();
            self.expect(&TokenKind::Revision)?;
            Some(self.parse_number()? as usize)
        } else {
            None
        };
        Ok(Statement::RolloutUndo(RolloutUndoStatement { name, namespace, revision }))
    }

    // Observability operations

    fn parse_ack_alert(&mut self) -> Result<Statement> {
        // ACK ALERT alert_id [MESSAGE 'msg']
        self.expect(&TokenKind::Ack)?;
        self.expect(&TokenKind::Alert)?;
        let alert_id = self.parse_identifier_or_string()?;
        let message = if self.check(&TokenKind::Message) {
            self.advance();
            Some(self.parse_string()?)
        } else {
            None
        };
        Ok(Statement::AckAlert(AckAlertStatement { alert_id, message }))
    }

    fn parse_silence_alert(&mut self) -> Result<Statement> {
        // SILENCE ALERT alert_id FOR 'duration'
        self.expect(&TokenKind::Silence)?;
        self.expect(&TokenKind::Alert)?;
        let alert_id = self.parse_identifier_or_string()?;
        self.expect(&TokenKind::For)?;
        let duration = self.parse_string()?;
        Ok(Statement::SilenceAlert(SilenceAlertStatement { alert_id, duration }))
    }

    fn parse_query_metrics(&mut self) -> Result<Statement> {
        // QUERY METRICS 'promql_query'
        self.expect(&TokenKind::Query)?;
        self.expect(&TokenKind::Metrics)?;
        let query = self.parse_string()?;
        Ok(Statement::QueryMetrics(QueryMetricsStatement { query, start: None, end: None, step: None }))
    }

    // Infrastructure operations

    fn parse_terminate_instance(&mut self) -> Result<Statement> {
        // TERMINATE INSTANCE instance_id
        self.expect(&TokenKind::Terminate)?;
        self.expect(&TokenKind::Instance)?;
        let instance_id = self.parse_identifier_or_string()?;
        Ok(Statement::TerminateInstance(TerminateInstanceStatement { instance_id }))
    }

    fn parse_create_snapshot(&mut self) -> Result<Statement> {
        // SNAPSHOT VOLUME volume_id [MESSAGE 'description']
        self.expect(&TokenKind::Snapshot)?;
        self.expect(&TokenKind::Volume)?;
        let volume_id = self.parse_identifier_or_string()?;
        let description = if self.check(&TokenKind::Message) {
            self.advance();
            Some(self.parse_string()?)
        } else {
            None
        };
        Ok(Statement::CreateSnapshot(CreateSnapshotStatement { volume_id, description }))
    }

    fn parse_invalidate_cache(&mut self) -> Result<Statement> {
        // INVALIDATE CACHE cache_id [PATTERN 'pattern']
        self.expect(&TokenKind::Invalidate)?;
        self.expect(&TokenKind::Cache)?;
        let cache_id = self.parse_identifier_or_string()?;
        let pattern = if self.check(&TokenKind::Pattern) {
            self.advance();
            Some(self.parse_string()?)
        } else {
            None
        };
        Ok(Statement::InvalidateCache(InvalidateCacheStatement { cache_id, pattern }))
    }

    // Helpers

    fn parse_resource_kind(&mut self) -> Result<String> {
        let kind = match self.current_kind() {
            TokenKind::Pod => "pod".to_string(),
            TokenKind::Deployment => "deployment".to_string(),
            TokenKind::StatefulSet => "statefulset".to_string(),
            TokenKind::ConfigMap => "configmap".to_string(),
            TokenKind::Secret => "secret".to_string(),
            TokenKind::Namespace => "namespace".to_string(),
            TokenKind::Node => "node".to_string(),
            TokenKind::Ingress => "ingress".to_string(),
            TokenKind::Job => "job".to_string(),
            TokenKind::CronJob => "cronjob".to_string(),
            TokenKind::Identifier(ref s) => s.clone(),
            _ => return Err(QlError::parse("expected resource kind", format!("{}", self.pos))),
        };
        self.advance();
        Ok(kind)
    }

    fn parse_optional_namespace(&mut self) -> Result<Option<String>> {
        if self.check(&TokenKind::In) {
            self.advance();
            self.expect(&TokenKind::Namespace)?;
            Ok(Some(self.parse_identifier()?))
        } else {
            Ok(None)
        }
    }

    fn parse_identifier(&mut self) -> Result<String> {
        if let TokenKind::Identifier(name) = self.current_kind().clone() {
            self.advance();
            Ok(name)
        } else {
            Err(QlError::parse("expected identifier", format!("{}", self.pos)))
        }
    }

    fn try_parse_identifier(&mut self) -> Option<String> {
        if let TokenKind::Identifier(name) = self.current_kind().clone() {
            self.advance();
            Some(name)
        } else { None }
    }

    fn parse_number(&mut self) -> Result<i64> {
        if let TokenKind::Number(n) = self.current_kind() {
            let n = *n;
            self.advance();
            Ok(n)
        } else {
            Err(QlError::parse("expected number", format!("{}", self.pos)))
        }
    }

    fn try_parse_number(&mut self) -> Option<i64> {
        if let TokenKind::Number(n) = self.current_kind() {
            let n = *n;
            self.advance();
            Some(n)
        } else { None }
    }

    fn parse_string(&mut self) -> Result<String> {
        if let TokenKind::String(s) = self.current_kind().clone() {
            self.advance();
            Ok(s)
        } else {
            Err(QlError::parse("expected string", format!("{}", self.pos)))
        }
    }

    fn parse_identifier_or_string(&mut self) -> Result<String> {
        match self.current_kind().clone() {
            TokenKind::Identifier(name) => { self.advance(); Ok(name) }
            TokenKind::String(s) => { self.advance(); Ok(s) }
            _ => Err(QlError::parse("expected identifier or string", format!("{}", self.pos))),
        }
    }

    fn expect(&mut self, kind: &TokenKind) -> Result<()> {
        if self.check(kind) {
            self.advance();
            Ok(())
        } else {
            Err(QlError::parse(format!("expected {:?}", kind), format!("{}", self.pos)))
        }
    }

    fn check(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(self.current_kind()) == std::mem::discriminant(kind)
    }

    fn advance(&mut self) {
        if !self.is_eof() { self.pos += 1; }
    }

    fn is_eof(&self) -> bool {
        matches!(self.current_kind(), TokenKind::Eof)
    }

    fn current_kind(&self) -> &TokenKind {
        self.tokens.get(self.pos).map(|t| &t.kind).unwrap_or(&TokenKind::Eof)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Lexer;

    fn parse(query: &str) -> Result<Statement> {
        let mut lexer = Lexer::new(query);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        parser.parse()
    }

    #[test]
    fn test_simple_select() {
        let stmt = parse("SELECT * FROM commits").unwrap();
        if let Statement::Select(s) = stmt {
            assert_eq!(s.columns, vec![Column::Star]);
            assert_eq!(s.table, "commits");
        } else {
            panic!("Expected SELECT statement");
        }
    }

    #[test]
    fn test_select_with_where() {
        let stmt = parse("SELECT * FROM commits WHERE author = 'elvis'").unwrap();
        if let Statement::Select(s) = stmt {
            assert!(s.where_clause.is_some());
        } else {
            panic!("Expected SELECT statement");
        }
    }

    #[test]
    fn test_select_with_limit() {
        let stmt = parse("SELECT * FROM commits LIMIT 10").unwrap();
        if let Statement::Select(s) = stmt {
            assert_eq!(s.limit, Some(10));
        } else {
            panic!("Expected SELECT statement");
        }
    }

    #[test]
    fn test_rebase() {
        let stmt = parse("REBASE feature ON main").unwrap();
        if let Statement::Rebase(r) = stmt {
            assert_eq!(r.branch, "feature");
            assert_eq!(r.onto, "main");
        } else {
            panic!("Expected REBASE statement");
        }
    }

    #[test]
    fn test_stash_push() {
        let stmt = parse("STASH PUSH 'WIP'").unwrap();
        if let Statement::Stash(s) = stmt {
            assert!(matches!(s.operation, StashOperation::Push { message: Some(_) }));
        } else {
            panic!("Expected STASH statement");
        }
    }

    #[test]
    fn test_push_simple() {
        let stmt = parse("PUSH").unwrap();
        if let Statement::Push(p) = stmt {
            assert!(p.remote.is_none());
            assert!(p.branch.is_none());
            assert!(!p.force);
        } else {
            panic!("Expected PUSH statement");
        }
    }

    #[test]
    fn test_push_with_remote_branch() {
        let stmt = parse("PUSH origin main").unwrap();
        if let Statement::Push(p) = stmt {
            assert_eq!(p.remote, Some("origin".to_string()));
            assert_eq!(p.branch, Some("main".to_string()));
            assert!(!p.force);
        } else {
            panic!("Expected PUSH statement");
        }
    }

    #[test]
    fn test_push_force() {
        let stmt = parse("PUSH FORCE origin main").unwrap();
        if let Statement::Push(p) = stmt {
            assert_eq!(p.remote, Some("origin".to_string()));
            assert_eq!(p.branch, Some("main".to_string()));
            assert!(p.force);
        } else {
            panic!("Expected PUSH statement");
        }
    }

    #[test]
    fn test_pull_simple() {
        let stmt = parse("PULL").unwrap();
        if let Statement::Pull(p) = stmt {
            assert!(p.remote.is_none());
            assert!(p.branch.is_none());
            assert!(!p.rebase);
        } else {
            panic!("Expected PULL statement");
        }
    }

    #[test]
    fn test_pull_with_remote_branch() {
        let stmt = parse("PULL origin main").unwrap();
        if let Statement::Pull(p) = stmt {
            assert_eq!(p.remote, Some("origin".to_string()));
            assert_eq!(p.branch, Some("main".to_string()));
            assert!(!p.rebase);
        } else {
            panic!("Expected PULL statement");
        }
    }

    #[test]
    fn test_pull_rebase() {
        let stmt = parse("PULL REBASE origin main").unwrap();
        if let Statement::Pull(p) = stmt {
            assert_eq!(p.remote, Some("origin".to_string()));
            assert_eq!(p.branch, Some("main".to_string()));
            assert!(p.rebase);
        } else {
            panic!("Expected PULL statement");
        }
    }

    #[test]
    fn test_fetch_simple() {
        let stmt = parse("FETCH").unwrap();
        if let Statement::Fetch(f) = stmt {
            assert!(f.remote.is_none());
            assert!(!f.prune);
        } else {
            panic!("Expected FETCH statement");
        }
    }

    #[test]
    fn test_fetch_with_remote() {
        let stmt = parse("FETCH origin").unwrap();
        if let Statement::Fetch(f) = stmt {
            assert_eq!(f.remote, Some("origin".to_string()));
            assert!(!f.prune);
        } else {
            panic!("Expected FETCH statement");
        }
    }

    #[test]
    fn test_fetch_prune() {
        let stmt = parse("FETCH PRUNE origin").unwrap();
        if let Statement::Fetch(f) = stmt {
            assert_eq!(f.remote, Some("origin".to_string()));
            assert!(f.prune);
        } else {
            panic!("Expected FETCH statement");
        }
    }

    #[test]
    fn test_select_multiple_columns() {
        let stmt = parse("SELECT id, name, author FROM commits").unwrap();
        if let Statement::Select(s) = stmt {
            assert_eq!(s.columns.len(), 3);
        } else {
            panic!("Expected SELECT");
        }
    }

    #[test]
    fn test_select_with_offset() {
        let stmt = parse("SELECT * FROM commits LIMIT 10 OFFSET 5").unwrap();
        if let Statement::Select(s) = stmt {
            assert_eq!(s.limit, Some(10));
            assert_eq!(s.offset, Some(5));
        } else {
            panic!("Expected SELECT");
        }
    }

    #[test]
    fn test_select_with_order_asc() {
        let stmt = parse("SELECT * FROM commits ORDER BY date ASC").unwrap();
        if let Statement::Select(s) = stmt {
            let order = s.order_by.unwrap();
            assert_eq!(order.len(), 1);
            assert!(!order[0].desc);
        } else {
            panic!("Expected SELECT");
        }
    }

    #[test]
    fn test_select_with_order_desc() {
        let stmt = parse("SELECT * FROM commits ORDER BY date DESC").unwrap();
        if let Statement::Select(s) = stmt {
            let order = s.order_by.unwrap();
            assert!(order[0].desc);
        } else {
            panic!("Expected SELECT");
        }
    }

    #[test]
    fn test_where_and() {
        let stmt = parse("SELECT * FROM commits WHERE author = 'elvis' AND date > '2025-01-01'").unwrap();
        if let Statement::Select(s) = stmt {
            assert!(s.where_clause.is_some());
            if let Some(Expression::Binary { op, .. }) = s.where_clause {
                assert_eq!(op, crate::BinaryOp::And);
            } else {
                panic!("Expected AND expression");
            }
        } else {
            panic!("Expected SELECT");
        }
    }

    #[test]
    fn test_where_or() {
        let stmt = parse("SELECT * FROM commits WHERE author = 'elvis' OR author = 'bob'").unwrap();
        if let Statement::Select(s) = stmt {
            if let Some(Expression::Binary { op, .. }) = s.where_clause {
                assert_eq!(op, crate::BinaryOp::Or);
            } else {
                panic!("Expected OR expression");
            }
        } else {
            panic!("Expected SELECT");
        }
    }

    #[test]
    fn test_where_like() {
        let stmt = parse("SELECT * FROM commits WHERE message LIKE '%fix%'").unwrap();
        if let Statement::Select(s) = stmt {
            if let Some(Expression::Like { pattern, .. }) = s.where_clause {
                assert_eq!(pattern, "%fix%");
            } else {
                panic!("Expected LIKE expression");
            }
        } else {
            panic!("Expected SELECT");
        }
    }

    #[test]
    fn test_where_comparison_operators() {
        // Test all comparison operators
        assert!(parse("SELECT * FROM commits WHERE count = 10").is_ok());
        assert!(parse("SELECT * FROM commits WHERE count != 10").is_ok());
        assert!(parse("SELECT * FROM commits WHERE count < 10").is_ok());
        assert!(parse("SELECT * FROM commits WHERE count > 10").is_ok());
        assert!(parse("SELECT * FROM commits WHERE count <= 10").is_ok());
        assert!(parse("SELECT * FROM commits WHERE count >= 10").is_ok());
    }

    #[test]
    fn test_stash_pop() {
        let stmt = parse("STASH POP").unwrap();
        if let Statement::Stash(s) = stmt {
            assert!(matches!(s.operation, StashOperation::Pop { index: None }));
        } else {
            panic!("Expected STASH");
        }
    }

    #[test]
    fn test_stash_apply() {
        let stmt = parse("STASH APPLY").unwrap();
        if let Statement::Stash(s) = stmt {
            assert!(matches!(s.operation, StashOperation::Apply { index: None }));
        } else {
            panic!("Expected STASH");
        }
    }

    #[test]
    fn test_stash_list() {
        let stmt = parse("STASH").unwrap();
        if let Statement::Stash(s) = stmt {
            assert!(matches!(s.operation, StashOperation::List));
        } else {
            panic!("Expected STASH");
        }
    }

    #[test]
    fn test_cherry_pick_multiple() {
        let stmt = parse("CHERRY_PICK abc123, def456, ghi789").unwrap();
        if let Statement::CherryPick(c) = stmt {
            assert_eq!(c.commits.len(), 3);
        } else {
            panic!("Expected CHERRY_PICK");
        }
    }

    #[test]
    fn test_select_from_all_tables() {
        // Test all table types can be parsed
        assert!(parse("SELECT * FROM commits").is_ok());
        assert!(parse("SELECT * FROM branches").is_ok());
        assert!(parse("SELECT * FROM tags").is_ok());
        assert!(parse("SELECT * FROM diff").is_ok());
        assert!(parse("SELECT * FROM blame").is_ok());
        assert!(parse("SELECT * FROM status").is_ok());
        assert!(parse("SELECT * FROM remotes").is_ok());
        assert!(parse("SELECT * FROM stashes").is_ok());
        assert!(parse("SELECT * FROM files").is_ok());
        assert!(parse("SELECT * FROM symbols").is_ok());
        assert!(parse("SELECT * FROM references").is_ok());
        assert!(parse("SELECT * FROM imports").is_ok());
    }

    #[test]
    fn test_error_missing_from() {
        let result = parse("SELECT *");
        assert!(result.is_err());
    }

    #[test]
    fn test_error_invalid_statement() {
        let result = parse("INVALID QUERY");
        assert!(result.is_err());
    }

    #[test]
    fn test_statement_with_semicolon() {
        let stmt = parse("SELECT * FROM commits;").unwrap();
        assert!(matches!(stmt, Statement::Select(_)));
    }

    // Kubernetes operations tests

    #[test]
    fn test_scale_deployment() {
        let stmt = parse("SCALE DEPLOYMENT myapp TO 5").unwrap();
        if let Statement::ScaleDeployment(s) = stmt {
            assert_eq!(s.name, "myapp");
            assert_eq!(s.replicas, 5);
            assert!(s.namespace.is_none());
        } else {
            panic!("Expected ScaleDeployment");
        }
    }

    #[test]
    fn test_scale_deployment_with_namespace() {
        let stmt = parse("SCALE DEPLOYMENT myapp TO 3 IN NAMESPACE production").unwrap();
        if let Statement::ScaleDeployment(s) = stmt {
            assert_eq!(s.name, "myapp");
            assert_eq!(s.replicas, 3);
            assert_eq!(s.namespace, Some("production".to_string()));
        } else {
            panic!("Expected ScaleDeployment");
        }
    }

    #[test]
    fn test_logs_pod() {
        let stmt = parse("LOGS POD mypod").unwrap();
        if let Statement::GetPodLogs(s) = stmt {
            assert_eq!(s.name, "mypod");
            assert!(s.namespace.is_none());
            assert!(s.tail.is_none());
            assert!(!s.follow);
        } else {
            panic!("Expected GetPodLogs");
        }
    }

    #[test]
    fn test_logs_pod_with_options() {
        let stmt = parse("LOGS POD mypod IN NAMESPACE default CONTAINER app TAIL 100 FOLLOW").unwrap();
        if let Statement::GetPodLogs(s) = stmt {
            assert_eq!(s.name, "mypod");
            assert_eq!(s.namespace, Some("default".to_string()));
            assert_eq!(s.container, Some("app".to_string()));
            assert_eq!(s.tail, Some(100));
            assert!(s.follow);
        } else {
            panic!("Expected GetPodLogs");
        }
    }

    #[test]
    fn test_describe_deployment() {
        let stmt = parse("DESCRIBE DEPLOYMENT myapp IN NAMESPACE production").unwrap();
        if let Statement::DescribeResource(s) = stmt {
            assert_eq!(s.kind, "deployment");
            assert_eq!(s.name, "myapp");
            assert_eq!(s.namespace, Some("production".to_string()));
        } else {
            panic!("Expected DescribeResource");
        }
    }

    #[test]
    fn test_rollout_undo() {
        let stmt = parse("ROLLOUT UNDO DEPLOYMENT myapp").unwrap();
        if let Statement::RolloutUndo(s) = stmt {
            assert_eq!(s.name, "myapp");
            assert!(s.namespace.is_none());
            assert!(s.revision.is_none());
        } else {
            panic!("Expected RolloutUndo");
        }
    }

    #[test]
    fn test_delete_pod() {
        let stmt = parse("DELETE POD mypod IN NAMESPACE default").unwrap();
        if let Statement::DeleteResource(s) = stmt {
            assert_eq!(s.kind, "pod");
            assert_eq!(s.name, "mypod");
            assert_eq!(s.namespace, Some("default".to_string()));
        } else {
            panic!("Expected DeleteResource");
        }
    }

    #[test]
    fn test_apply_resource() {
        let stmt = parse("APPLY FILE 'deployment.yaml'").unwrap();
        if let Statement::ApplyResource(s) = stmt {
            assert_eq!(s.file, "deployment.yaml");
            assert!(s.namespace.is_none());
        } else {
            panic!("Expected ApplyResource");
        }
    }

    // Observability operations tests

    #[test]
    fn test_create_alert() {
        let stmt = parse("CREATE ALERT high_error_rate WHEN 'error_rate > 0.05' SEVERITY critical").unwrap();
        if let Statement::CreateAlert(s) = stmt {
            assert_eq!(s.name, "high_error_rate");
            assert_eq!(s.condition, "error_rate > 0.05");
            assert_eq!(s.severity, "critical");
            assert!(s.message.is_none());
        } else {
            panic!("Expected CreateAlert");
        }
    }

    #[test]
    fn test_ack_alert() {
        let stmt = parse("ACK ALERT 'alert-123' MESSAGE 'Acknowledged by operator'").unwrap();
        if let Statement::AckAlert(s) = stmt {
            assert_eq!(s.alert_id, "alert-123");
            assert_eq!(s.message, Some("Acknowledged by operator".to_string()));
        } else {
            panic!("Expected AckAlert");
        }
    }

    #[test]
    fn test_silence_alert() {
        let stmt = parse("SILENCE ALERT 'alert-123' FOR '1h'").unwrap();
        if let Statement::SilenceAlert(s) = stmt {
            assert_eq!(s.alert_id, "alert-123");
            assert_eq!(s.duration, "1h");
        } else {
            panic!("Expected SilenceAlert");
        }
    }

    #[test]
    fn test_query_metrics() {
        let stmt = parse("QUERY METRICS 'rate(http_requests_total[5m])'").unwrap();
        if let Statement::QueryMetrics(s) = stmt {
            assert_eq!(s.query, "rate(http_requests_total[5m])");
        } else {
            panic!("Expected QueryMetrics");
        }
    }

    // Infrastructure operations tests

    #[test]
    fn test_start_instance() {
        let stmt = parse("START INSTANCE 'i-12345'").unwrap();
        if let Statement::StartInstance(s) = stmt {
            assert_eq!(s.instance_id, "i-12345");
        } else {
            panic!("Expected StartInstance");
        }
    }

    #[test]
    fn test_stop_instance() {
        let stmt = parse("STOP INSTANCE 'i-12345'").unwrap();
        if let Statement::StopInstance(s) = stmt {
            assert_eq!(s.instance_id, "i-12345");
        } else {
            panic!("Expected StopInstance");
        }
    }

    #[test]
    fn test_terminate_instance() {
        let stmt = parse("TERMINATE INSTANCE 'i-12345'").unwrap();
        if let Statement::TerminateInstance(s) = stmt {
            assert_eq!(s.instance_id, "i-12345");
        } else {
            panic!("Expected TerminateInstance");
        }
    }

    #[test]
    fn test_create_snapshot() {
        let stmt = parse("CREATE SNAPSHOT OF 'vol-12345' MESSAGE 'Backup before upgrade'").unwrap();
        if let Statement::CreateSnapshot(s) = stmt {
            assert_eq!(s.volume_id, "vol-12345");
            assert_eq!(s.description, Some("Backup before upgrade".to_string()));
        } else {
            panic!("Expected CreateSnapshot");
        }
    }

    #[test]
    fn test_scale_database() {
        let stmt = parse("SCALE DATABASE 'db-12345' TO 'db.r5.2xlarge'").unwrap();
        if let Statement::ScaleDatabase(s) = stmt {
            assert_eq!(s.database_id, "db-12345");
            assert_eq!(s.new_size, "db.r5.2xlarge");
        } else {
            panic!("Expected ScaleDatabase");
        }
    }

    #[test]
    fn test_invalidate_cache() {
        let stmt = parse("INVALIDATE CACHE 'cache-12345' PATTERN 'user:*'").unwrap();
        if let Statement::InvalidateCache(s) = stmt {
            assert_eq!(s.cache_id, "cache-12345");
            assert_eq!(s.pattern, Some("user:*".to_string()));
        } else {
            panic!("Expected InvalidateCache");
        }
    }

    // New table support tests

    #[test]
    fn test_select_kubernetes_tables() {
        assert!(parse("SELECT * FROM pods").is_ok());
        assert!(parse("SELECT * FROM deployments").is_ok());
        assert!(parse("SELECT * FROM services").is_ok());
        assert!(parse("SELECT * FROM namespaces").is_ok());
        assert!(parse("SELECT * FROM nodes").is_ok());
    }

    #[test]
    fn test_select_observability_tables() {
        assert!(parse("SELECT * FROM metrics").is_ok());
        assert!(parse("SELECT * FROM logs").is_ok());
        assert!(parse("SELECT * FROM traces").is_ok());
        assert!(parse("SELECT * FROM alerts").is_ok());
        assert!(parse("SELECT * FROM dashboards").is_ok());
    }

    #[test]
    fn test_select_infrastructure_tables() {
        assert!(parse("SELECT * FROM instances").is_ok());
        assert!(parse("SELECT * FROM vpcs").is_ok());
        assert!(parse("SELECT * FROM subnets").is_ok());
        assert!(parse("SELECT * FROM databases").is_ok());
        assert!(parse("SELECT * FROM storage").is_ok());
    }

    #[test]
    fn test_restart_deployment() {
        let stmt = parse("RESTART DEPLOYMENT myapp IN NAMESPACE production").unwrap();
        if let Statement::RestartDeployment(s) = stmt {
            assert_eq!(s.name, "myapp");
            assert_eq!(s.namespace, Some("production".to_string()));
        } else {
            panic!("Expected RestartDeployment");
        }
    }

    #[test]
    fn test_exec_pod() {
        let stmt = parse("EXEC POD mypod 'ls -la' IN NAMESPACE default").unwrap();
        if let Statement::ExecPod(s) = stmt {
            assert_eq!(s.name, "mypod");
            assert_eq!(s.command, "ls -la");
            assert_eq!(s.namespace, Some("default".to_string()));
        } else {
            panic!("Expected ExecPod");
        }
    }

    // Qualified table name tests

    #[test]
    fn test_qualified_table_bare() {
        let stmt = parse("SELECT * FROM pods").unwrap();
        if let Statement::Select(s) = stmt {
            assert_eq!(s.schema, None);
            assert_eq!(s.table, "pods");
        } else {
            panic!("Expected SELECT statement");
        }
    }

    #[test]
    fn test_qualified_table_prefix() {
        let stmt = parse("SELECT * FROM kql.pods").unwrap();
        if let Statement::Select(s) = stmt {
            assert_eq!(s.schema, Some("kql".to_string()));
            assert_eq!(s.table, "pods");
        } else {
            panic!("Expected SELECT statement");
        }
    }

    #[test]
    fn test_qualified_table_domain() {
        let stmt = parse("SELECT * FROM kubernetes.deployments").unwrap();
        if let Statement::Select(s) = stmt {
            assert_eq!(s.schema, Some("kubernetes".to_string()));
            assert_eq!(s.table, "deployments");
        } else {
            panic!("Expected SELECT statement");
        }
    }

    #[test]
    fn test_qualified_table_with_where() {
        let stmt = parse("SELECT * FROM kql.pods WHERE status = 'Running'").unwrap();
        if let Statement::Select(s) = stmt {
            assert_eq!(s.schema, Some("kql".to_string()));
            assert_eq!(s.table, "pods");
            assert!(s.where_clause.is_some());
        } else {
            panic!("Expected SELECT statement");
        }
    }

    #[test]
    fn test_qualified_table_identifier_schema() {
        let stmt = parse("SELECT * FROM myschema.mytable").unwrap();
        if let Statement::Select(s) = stmt {
            assert_eq!(s.schema, Some("myschema".to_string()));
            assert_eq!(s.table, "mytable");
        } else {
            panic!("Expected SELECT statement");
        }
    }

    #[test]
    fn test_qualified_table_oql() {
        let stmt = parse("SELECT * FROM oql.metrics WHERE name = 'cpu_usage'").unwrap();
        if let Statement::Select(s) = stmt {
            assert_eq!(s.schema, Some("oql".to_string()));
            assert_eq!(s.table, "metrics");
            assert!(s.where_clause.is_some());
        } else {
            panic!("Expected SELECT statement");
        }
    }

    #[test]
    fn test_qualified_table_iql() {
        let stmt = parse("SELECT * FROM iql.instances LIMIT 10").unwrap();
        if let Statement::Select(s) = stmt {
            assert_eq!(s.schema, Some("iql".to_string()));
            assert_eq!(s.table, "instances");
            assert_eq!(s.limit, Some(10));
        } else {
            panic!("Expected SELECT statement");
        }
    }
}
