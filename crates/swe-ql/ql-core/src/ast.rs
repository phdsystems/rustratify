//! Abstract Syntax Tree nodes

use serde::{Deserialize, Serialize};

/// Root statement types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Statement {
    Select(SelectStatement),
    Insert(InsertStatement),
    Update(UpdateStatement),
    Delete(DeleteStatement),
    // Git operations
    Rebase(RebaseStatement),
    Stash(StashStatement),
    CherryPick(CherryPickStatement),
    Merge(MergeStatement),
    Checkout(CheckoutStatement),
    Push(PushStatement),
    Pull(PullStatement),
    Fetch(FetchStatement),
    // Docker operations
    StartContainer(StartContainerStatement),
    StopContainer(StopContainerStatement),
    RestartContainer(RestartContainerStatement),
    RemoveContainer(RemoveContainerStatement),
    ExecContainer(ExecContainerStatement),
    PullImage(PullImageStatement),
    RemoveImage(RemoveImageStatement),
    BuildImage(BuildImageStatement),
    CreateVolume(CreateVolumeStatement),
    RemoveVolume(RemoveVolumeStatement),
    CreateNetwork(CreateNetworkStatement),
    RemoveNetwork(RemoveNetworkStatement),
    ComposeUp(ComposeUpStatement),
    ComposeDown(ComposeDownStatement),
    ComposeRestart(ComposeRestartStatement),
    // Kubernetes operations
    ApplyResource(ApplyResourceStatement),
    DeleteResource(DeleteResourceStatement),
    ScaleDeployment(ScaleDeploymentStatement),
    RestartDeployment(RestartDeploymentStatement),
    GetPodLogs(GetPodLogsStatement),
    ExecPod(ExecPodStatement),
    DescribeResource(DescribeResourceStatement),
    RolloutUndo(RolloutUndoStatement),
    // Observability operations
    CreateAlert(CreateAlertStatement),
    AckAlert(AckAlertStatement),
    SilenceAlert(SilenceAlertStatement),
    QueryMetrics(QueryMetricsStatement),
    // Infrastructure operations
    StartInstance(StartInstanceStatement),
    StopInstance(StopInstanceStatement),
    TerminateInstance(TerminateInstanceStatement),
    CreateSnapshot(CreateSnapshotStatement),
    ScaleDatabase(ScaleDatabaseStatement),
    InvalidateCache(InvalidateCacheStatement),
    // Secrets operations
    RotateSecret(RotateSecretStatement),
    RevokeAccess(RevokeAccessStatement),
    GrantAccess(GrantAccessStatement),
    CreateSecret(CreateSecretStatement),
    // Projects operations
    CreateIssue(CreateIssueStatement),
    AssignIssue(AssignIssueStatement),
    TransitionIssue(TransitionIssueStatement),
    CloseIssue(CloseIssueStatement),
    AddComment(AddCommentStatement),
    // Artifacts operations
    PublishPackage(PublishPackageStatement),
    DeprecatePackage(DeprecatePackageStatement),
    PromoteImage(PromoteImageStatement),
    DeleteVersion(DeleteVersionStatement),
}

/// A qualified table reference supporting optional schema prefix
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QualifiedTable {
    /// Optional schema qualifier (e.g., "kql", "kubernetes", "k8s")
    pub schema: Option<String>,
    /// Table name
    pub table: String,
}

impl QualifiedTable {
    /// Create a bare (unqualified) table reference
    pub fn bare(table: impl Into<String>) -> Self {
        Self {
            schema: None,
            table: table.into(),
        }
    }

    /// Create a qualified table reference
    pub fn qualified(schema: impl Into<String>, table: impl Into<String>) -> Self {
        Self {
            schema: Some(schema.into()),
            table: table.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SelectStatement {
    pub columns: Vec<Column>,
    /// Optional schema qualifier for the table (e.g., "kql" in "kql.pods")
    pub schema: Option<String>,
    pub table: String,
    pub where_clause: Option<Expression>,
    pub order_by: Option<Vec<OrderByColumn>>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Column {
    Star,
    Named(String),
    Aliased { name: String, alias: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderByColumn {
    pub name: String,
    pub desc: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InsertStatement {
    pub table: String,
    pub columns: Vec<String>,
    pub values: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdateStatement {
    pub table: String,
    pub assignments: Vec<(String, Value)>,
    pub where_clause: Option<Expression>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeleteStatement {
    pub table: String,
    pub where_clause: Option<Expression>,
}

// Git statements

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RebaseStatement {
    pub branch: String,
    pub onto: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StashStatement {
    pub operation: StashOperation,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StashOperation {
    Push { message: Option<String> },
    Pop { index: Option<usize> },
    Apply { index: Option<usize> },
    List,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CherryPickStatement {
    pub commits: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeStatement {
    pub branch: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckoutStatement {
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PushStatement {
    pub remote: Option<String>,
    pub branch: Option<String>,
    pub force: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PullStatement {
    pub remote: Option<String>,
    pub branch: Option<String>,
    pub rebase: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FetchStatement {
    pub remote: Option<String>,
    pub prune: bool,
}

// Docker statements

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StartContainerStatement {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StopContainerStatement {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RestartContainerStatement {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoveContainerStatement {
    pub name: String,
    pub force: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExecContainerStatement {
    pub name: String,
    pub command: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PullImageStatement {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoveImageStatement {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuildImageStatement {
    pub tag: String,
    pub dockerfile: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateVolumeStatement {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoveVolumeStatement {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateNetworkStatement {
    pub name: String,
    pub driver: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoveNetworkStatement {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComposeUpStatement {
    pub file: String,
    pub detach: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComposeDownStatement {
    pub file: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComposeRestartStatement {
    pub file: Option<String>,
    pub service: Option<String>,
}

// Kubernetes statements

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApplyResourceStatement {
    pub file: String,
    pub namespace: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeleteResourceStatement {
    pub kind: String,
    pub name: String,
    pub namespace: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScaleDeploymentStatement {
    pub name: String,
    pub replicas: usize,
    pub namespace: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RestartDeploymentStatement {
    pub name: String,
    pub namespace: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GetPodLogsStatement {
    pub name: String,
    pub namespace: Option<String>,
    pub container: Option<String>,
    pub tail: Option<usize>,
    pub follow: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExecPodStatement {
    pub name: String,
    pub namespace: Option<String>,
    pub container: Option<String>,
    pub command: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DescribeResourceStatement {
    pub kind: String,
    pub name: String,
    pub namespace: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RolloutUndoStatement {
    pub name: String,
    pub namespace: Option<String>,
    pub revision: Option<usize>,
}

// Observability statements

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateAlertStatement {
    pub name: String,
    pub condition: String,
    pub severity: String,
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AckAlertStatement {
    pub alert_id: String,
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SilenceAlertStatement {
    pub alert_id: String,
    pub duration: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueryMetricsStatement {
    pub query: String,
    pub start: Option<String>,
    pub end: Option<String>,
    pub step: Option<String>,
}

// Infrastructure statements

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StartInstanceStatement {
    pub instance_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StopInstanceStatement {
    pub instance_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TerminateInstanceStatement {
    pub instance_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateSnapshotStatement {
    pub volume_id: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScaleDatabaseStatement {
    pub database_id: String,
    pub new_size: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InvalidateCacheStatement {
    pub cache_id: String,
    pub pattern: Option<String>,
}

// Secrets statements

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RotateSecretStatement {
    pub secret_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RevokeAccessStatement {
    pub secret_id: String,
    pub principal: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GrantAccessStatement {
    pub secret_id: String,
    pub principal: String,
    pub permissions: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateSecretStatement {
    pub name: String,
    pub vault: String,
    pub value: String,
}

// Projects statements (TQL)

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateIssueStatement {
    pub title: String,
    pub description: Option<String>,
    pub project: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssignIssueStatement {
    pub issue_id: String,
    pub assignee: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransitionIssueStatement {
    pub issue_id: String,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CloseIssueStatement {
    pub issue_id: String,
    pub resolution: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AddCommentStatement {
    pub issue_id: String,
    pub comment: String,
}

// Artifacts statements

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PublishPackageStatement {
    pub package_name: String,
    pub version: String,
    pub registry: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeprecatePackageStatement {
    pub package_name: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PromoteImageStatement {
    pub image_id: String,
    pub new_tag: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeleteVersionStatement {
    pub artifact_id: String,
    pub version: String,
}

// Expressions

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expression {
    Binary { left: Box<Expression>, op: BinaryOp, right: Box<Expression> },
    Comparison { left: Box<Expression>, op: CompareOp, right: Box<Expression> },
    Not(Box<Expression>),
    Like { expr: Box<Expression>, pattern: String },
    In { expr: Box<Expression>, values: Vec<Value> },
    IsNull { expr: Box<Expression>, negated: bool },
    Column(String),
    Literal(Value),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BinaryOp {
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CompareOp {
    Eq, Ne, Lt, Gt, Le, Ge,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Value {
    String(String),
    Number(i64),
    Float(f64),
    Boolean(bool),
    Null,
    Array(Vec<Value>),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_select_statement() {
        let stmt = SelectStatement {
            columns: vec![Column::Star],
            schema: None,
            table: "commits".to_string(),
            where_clause: None,
            order_by: None,
            limit: Some(10),
            offset: None,
        };
        assert_eq!(stmt.columns.len(), 1);
        assert_eq!(stmt.limit, Some(10));
    }

    #[test]
    fn test_qualified_table() {
        // Bare table
        let bare = QualifiedTable::bare("pods");
        assert_eq!(bare.schema, None);
        assert_eq!(bare.table, "pods");

        // Qualified table
        let qualified = QualifiedTable::qualified("kql", "pods");
        assert_eq!(qualified.schema, Some("kql".to_string()));
        assert_eq!(qualified.table, "pods");
    }

    #[test]
    fn test_expression_comparison() {
        let expr = Expression::Comparison {
            left: Box::new(Expression::Column("author".to_string())),
            op: CompareOp::Eq,
            right: Box::new(Expression::Literal(Value::String("elvis".to_string()))),
        };

        if let Expression::Comparison { op, .. } = expr {
            assert_eq!(op, CompareOp::Eq);
        } else {
            panic!("Expected Comparison expression");
        }
    }

    #[test]
    fn test_rebase_statement() {
        let stmt = RebaseStatement {
            branch: "feature".to_string(),
            onto: "main".to_string(),
        };
        assert_eq!(stmt.branch, "feature");
        assert_eq!(stmt.onto, "main");
    }
}
