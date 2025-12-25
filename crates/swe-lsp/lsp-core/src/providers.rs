//! Built-in LSP providers

use crate::client::JsonRpcClient;
use async_trait::async_trait;
use lsp_common::{
    CompletionItem, CompletionItemKind, Diagnostic, DiagnosticSeverity, DocumentSymbol, Hover,
    Location, LspError, Position, Range, ServerCapabilities, ServerConfig, TextEdit,
};
use lsp_spi::LspProvider;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Server configuration tuple: (name, command, args, extensions, root_patterns)
type ServerConfigTuple = (&'static str, &'static str, &'static [&'static str], &'static [&'static str], &'static [&'static str]);

/// Built-in server configurations
pub static BUILTIN_SERVERS: &[ServerConfigTuple] = &[
    (
        "rust-analyzer",
        "rust-analyzer",
        &[],
        &["rs"],
        &["Cargo.toml", "rust-project.json"],
    ),
    (
        "pyright",
        "pyright-langserver",
        &["--stdio"],
        &["py", "pyi"],
        &["pyproject.toml", "setup.py"],
    ),
    (
        "typescript-language-server",
        "typescript-language-server",
        &["--stdio"],
        &["ts", "tsx", "js", "jsx"],
        &["package.json", "tsconfig.json"],
    ),
    (
        "clangd",
        "clangd",
        &[],
        &["c", "cpp", "cc", "cxx", "h", "hpp"],
        &["compile_commands.json", ".clangd"],
    ),
    (
        "gopls",
        "gopls",
        &[],
        &["go"],
        &["go.mod", "go.work"],
    ),
];

/// Get default server configurations
pub fn default_configs() -> Vec<ServerConfig> {
    BUILTIN_SERVERS
        .iter()
        .map(|(name, cmd, args, exts, roots)| {
            ServerConfig::new(*name, *cmd)
                .with_args(args.iter().map(|s| s.to_string()).collect())
                .with_extensions(exts.to_vec())
                .with_root_patterns(roots.to_vec())
        })
        .collect()
}

/// Generic LSP provider using JSON-RPC
pub struct GenericProvider {
    config: ServerConfig,
    client: JsonRpcClient,
    diagnostics: Arc<Mutex<HashMap<String, Vec<Diagnostic>>>>,
    document_versions: Arc<Mutex<HashMap<String, i32>>>,
}

impl GenericProvider {
    pub fn new(config: ServerConfig) -> Self {
        Self {
            config,
            client: JsonRpcClient::new(),
            diagnostics: Arc::new(Mutex::new(HashMap::new())),
            document_versions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    #[cfg(test)]
    fn file_to_uri(path: &Path) -> String {
        format!("file://{}", path.display())
    }
}

#[async_trait]
impl LspProvider for GenericProvider {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn extensions(&self) -> &[String] {
        &self.config.file_extensions
    }

    async fn start(&mut self) -> Result<(), LspError> {
        self.client.start(&self.config.command, &self.config.args).await?;

        // Set up diagnostics handler
        let diags = self.diagnostics.clone();
        self.client
            .set_notification_handler(move |method, params| {
                if method == "textDocument/publishDiagnostics" {
                    if let Ok(p) = serde_json::from_value::<lsp_types::PublishDiagnosticsParams>(params)
                    {
                        let uri = p.uri.to_string();
                        let converted: Vec<Diagnostic> = p
                            .diagnostics
                            .into_iter()
                            .map(|d| Diagnostic {
                                range: Range {
                                    start: Position::new(d.range.start.line, d.range.start.character),
                                    end: Position::new(d.range.end.line, d.range.end.character),
                                },
                                severity: d.severity.map(|s| match s {
                                    lsp_types::DiagnosticSeverity::ERROR => DiagnosticSeverity::Error,
                                    lsp_types::DiagnosticSeverity::WARNING => DiagnosticSeverity::Warning,
                                    lsp_types::DiagnosticSeverity::INFORMATION => {
                                        DiagnosticSeverity::Information
                                    }
                                    lsp_types::DiagnosticSeverity::HINT => DiagnosticSeverity::Hint,
                                    _ => DiagnosticSeverity::Information,
                                }),
                                code: d.code.map(|c| match c {
                                    lsp_types::NumberOrString::Number(n) => n.to_string(),
                                    lsp_types::NumberOrString::String(s) => s,
                                }),
                                source: d.source,
                                message: d.message,
                            })
                            .collect();

                        let diags = diags.clone();
                        tokio::spawn(async move {
                            diags.lock().await.insert(uri, converted);
                        });
                    }
                }
            })
            .await;

        Ok(())
    }

    async fn initialize(&mut self, workspace_root: &Path) -> Result<ServerCapabilities, LspError> {
        let uri = lsp_types::Url::from_file_path(workspace_root)
            .map_err(|_| LspError::Protocol("Invalid workspace path".to_string()))?;

        #[allow(deprecated)] // root_uri is deprecated but workspace_folders requires more complex setup
        let params = lsp_types::InitializeParams {
            root_uri: Some(uri),
            capabilities: lsp_types::ClientCapabilities {
                text_document: Some(lsp_types::TextDocumentClientCapabilities {
                    completion: Some(lsp_types::CompletionClientCapabilities {
                        completion_item: Some(lsp_types::CompletionItemCapability {
                            snippet_support: Some(true),
                            ..Default::default()
                        }),
                        ..Default::default()
                    }),
                    hover: Some(lsp_types::HoverClientCapabilities {
                        content_format: Some(vec![lsp_types::MarkupKind::Markdown]),
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
                ..Default::default()
            },
            ..Default::default()
        };

        let response = self
            .client
            .request("initialize", serde_json::to_value(params).unwrap())
            .await?;

        let _: lsp_types::InitializeResult =
            serde_json::from_value(response).map_err(|e| LspError::Json(e.to_string()))?;

        // Send initialized notification
        self.client
            .notify(
                "initialized",
                serde_json::to_value(lsp_types::InitializedParams {}).unwrap(),
            )
            .await?;

        Ok(ServerCapabilities::all())
    }

    async fn shutdown(&mut self) -> Result<(), LspError> {
        self.client.shutdown().await
    }

    fn is_running(&self) -> bool {
        self.client.is_running()
    }

    async fn did_open(
        &mut self,
        uri: &str,
        language_id: &str,
        version: i32,
        text: &str,
    ) -> Result<(), LspError> {
        self.document_versions
            .lock()
            .await
            .insert(uri.to_string(), version);

        let params = lsp_types::DidOpenTextDocumentParams {
            text_document: lsp_types::TextDocumentItem {
                uri: lsp_types::Url::parse(uri).unwrap(),
                language_id: language_id.to_string(),
                version,
                text: text.to_string(),
            },
        };

        self.client
            .notify("textDocument/didOpen", serde_json::to_value(params).unwrap())
            .await
    }

    async fn did_change(&mut self, uri: &str, version: i32, text: &str) -> Result<(), LspError> {
        self.document_versions
            .lock()
            .await
            .insert(uri.to_string(), version);

        let params = lsp_types::DidChangeTextDocumentParams {
            text_document: lsp_types::VersionedTextDocumentIdentifier {
                uri: lsp_types::Url::parse(uri).unwrap(),
                version,
            },
            content_changes: vec![lsp_types::TextDocumentContentChangeEvent {
                range: None,
                range_length: None,
                text: text.to_string(),
            }],
        };

        self.client
            .notify("textDocument/didChange", serde_json::to_value(params).unwrap())
            .await
    }

    async fn did_close(&mut self, uri: &str) -> Result<(), LspError> {
        self.document_versions.lock().await.remove(uri);

        let params = lsp_types::DidCloseTextDocumentParams {
            text_document: lsp_types::TextDocumentIdentifier {
                uri: lsp_types::Url::parse(uri).unwrap(),
            },
        };

        self.client
            .notify("textDocument/didClose", serde_json::to_value(params).unwrap())
            .await
    }

    async fn completion(
        &mut self,
        uri: &str,
        position: Position,
    ) -> Result<Vec<CompletionItem>, LspError> {
        let params = lsp_types::CompletionParams {
            text_document_position: lsp_types::TextDocumentPositionParams {
                text_document: lsp_types::TextDocumentIdentifier {
                    uri: lsp_types::Url::parse(uri).unwrap(),
                },
                position: lsp_types::Position {
                    line: position.line,
                    character: position.character,
                },
            },
            work_done_progress_params: Default::default(),
            partial_result_params: Default::default(),
            context: None,
        };

        let response = self
            .client
            .request("textDocument/completion", serde_json::to_value(params).unwrap())
            .await?;

        let items: Vec<lsp_types::CompletionItem> = match response {
            serde_json::Value::Array(arr) => {
                serde_json::from_value(serde_json::Value::Array(arr)).unwrap_or_default()
            }
            serde_json::Value::Object(_) => {
                if let Ok(list) = serde_json::from_value::<lsp_types::CompletionList>(response) {
                    list.items
                } else {
                    Vec::new()
                }
            }
            _ => Vec::new(),
        };

        Ok(items
            .into_iter()
            .map(|i| CompletionItem {
                label: i.label,
                kind: i.kind.map(convert_completion_kind),
                detail: i.detail,
                documentation: i.documentation.map(|d| match d {
                    lsp_types::Documentation::String(s) => s,
                    lsp_types::Documentation::MarkupContent(m) => m.value,
                }),
                insert_text: i.insert_text,
                sort_text: i.sort_text,
            })
            .collect())
    }

    async fn hover(&mut self, uri: &str, position: Position) -> Result<Option<Hover>, LspError> {
        let params = lsp_types::HoverParams {
            text_document_position_params: lsp_types::TextDocumentPositionParams {
                text_document: lsp_types::TextDocumentIdentifier {
                    uri: lsp_types::Url::parse(uri).unwrap(),
                },
                position: lsp_types::Position {
                    line: position.line,
                    character: position.character,
                },
            },
            work_done_progress_params: Default::default(),
        };

        let response = self
            .client
            .request("textDocument/hover", serde_json::to_value(params).unwrap())
            .await?;

        if response.is_null() {
            return Ok(None);
        }

        let hover: lsp_types::Hover =
            serde_json::from_value(response).map_err(|e| LspError::Json(e.to_string()))?;

        let contents = match hover.contents {
            lsp_types::HoverContents::Scalar(ms) => match ms {
                lsp_types::MarkedString::String(s) => s,
                lsp_types::MarkedString::LanguageString(ls) => ls.value,
            },
            lsp_types::HoverContents::Array(arr) => arr
                .into_iter()
                .map(|ms| match ms {
                    lsp_types::MarkedString::String(s) => s,
                    lsp_types::MarkedString::LanguageString(ls) => ls.value,
                })
                .collect::<Vec<_>>()
                .join("\n\n"),
            lsp_types::HoverContents::Markup(mc) => mc.value,
        };

        Ok(Some(Hover {
            contents,
            range: hover.range.map(|r| Range {
                start: Position::new(r.start.line, r.start.character),
                end: Position::new(r.end.line, r.end.character),
            }),
        }))
    }

    async fn goto_definition(
        &mut self,
        uri: &str,
        position: Position,
    ) -> Result<Vec<Location>, LspError> {
        let params = lsp_types::GotoDefinitionParams {
            text_document_position_params: lsp_types::TextDocumentPositionParams {
                text_document: lsp_types::TextDocumentIdentifier {
                    uri: lsp_types::Url::parse(uri).unwrap(),
                },
                position: lsp_types::Position {
                    line: position.line,
                    character: position.character,
                },
            },
            work_done_progress_params: Default::default(),
            partial_result_params: Default::default(),
        };

        let response = self
            .client
            .request("textDocument/definition", serde_json::to_value(params).unwrap())
            .await?;

        if response.is_null() {
            return Ok(Vec::new());
        }

        let locations: Vec<lsp_types::Location> = match response {
            serde_json::Value::Array(arr) => {
                serde_json::from_value(serde_json::Value::Array(arr)).unwrap_or_default()
            }
            serde_json::Value::Object(_) => {
                vec![serde_json::from_value(response).unwrap_or_else(|_| lsp_types::Location {
                    uri: lsp_types::Url::parse("file:///").unwrap(),
                    range: Default::default(),
                })]
            }
            _ => Vec::new(),
        };

        Ok(locations
            .into_iter()
            .map(|l| Location {
                uri: l.uri.to_string(),
                range: Range {
                    start: Position::new(l.range.start.line, l.range.start.character),
                    end: Position::new(l.range.end.line, l.range.end.character),
                },
            })
            .collect())
    }

    async fn find_references(
        &mut self,
        uri: &str,
        position: Position,
    ) -> Result<Vec<Location>, LspError> {
        let params = lsp_types::ReferenceParams {
            text_document_position: lsp_types::TextDocumentPositionParams {
                text_document: lsp_types::TextDocumentIdentifier {
                    uri: lsp_types::Url::parse(uri).unwrap(),
                },
                position: lsp_types::Position {
                    line: position.line,
                    character: position.character,
                },
            },
            work_done_progress_params: Default::default(),
            partial_result_params: Default::default(),
            context: lsp_types::ReferenceContext {
                include_declaration: true,
            },
        };

        let response = self
            .client
            .request("textDocument/references", serde_json::to_value(params).unwrap())
            .await?;

        if response.is_null() {
            return Ok(Vec::new());
        }

        let locations: Vec<lsp_types::Location> =
            serde_json::from_value(response).unwrap_or_default();

        Ok(locations
            .into_iter()
            .map(|l| Location {
                uri: l.uri.to_string(),
                range: Range {
                    start: Position::new(l.range.start.line, l.range.start.character),
                    end: Position::new(l.range.end.line, l.range.end.character),
                },
            })
            .collect())
    }

    async fn document_symbols(&mut self, uri: &str) -> Result<Vec<DocumentSymbol>, LspError> {
        let params = lsp_types::DocumentSymbolParams {
            text_document: lsp_types::TextDocumentIdentifier {
                uri: lsp_types::Url::parse(uri).unwrap(),
            },
            work_done_progress_params: Default::default(),
            partial_result_params: Default::default(),
        };

        let _response = self
            .client
            .request("textDocument/documentSymbol", serde_json::to_value(params).unwrap())
            .await?;

        // TODO: Convert response to DocumentSymbol
        Ok(Vec::new())
    }

    async fn format(&mut self, uri: &str) -> Result<Vec<TextEdit>, LspError> {
        let params = lsp_types::DocumentFormattingParams {
            text_document: lsp_types::TextDocumentIdentifier {
                uri: lsp_types::Url::parse(uri).unwrap(),
            },
            options: lsp_types::FormattingOptions {
                tab_size: 4,
                insert_spaces: true,
                ..Default::default()
            },
            work_done_progress_params: Default::default(),
        };

        let response = self
            .client
            .request("textDocument/formatting", serde_json::to_value(params).unwrap())
            .await?;

        if response.is_null() {
            return Ok(Vec::new());
        }

        let edits: Vec<lsp_types::TextEdit> =
            serde_json::from_value(response).unwrap_or_default();

        Ok(edits
            .into_iter()
            .map(|e| TextEdit {
                range: Range {
                    start: Position::new(e.range.start.line, e.range.start.character),
                    end: Position::new(e.range.end.line, e.range.end.character),
                },
                new_text: e.new_text,
            })
            .collect())
    }

    async fn get_diagnostics(&self, uri: &str) -> Vec<Diagnostic> {
        self.diagnostics
            .lock()
            .await
            .get(uri)
            .cloned()
            .unwrap_or_default()
    }
}

fn convert_completion_kind(kind: lsp_types::CompletionItemKind) -> CompletionItemKind {
    match kind {
        lsp_types::CompletionItemKind::TEXT => CompletionItemKind::Text,
        lsp_types::CompletionItemKind::METHOD => CompletionItemKind::Method,
        lsp_types::CompletionItemKind::FUNCTION => CompletionItemKind::Function,
        lsp_types::CompletionItemKind::CONSTRUCTOR => CompletionItemKind::Constructor,
        lsp_types::CompletionItemKind::FIELD => CompletionItemKind::Field,
        lsp_types::CompletionItemKind::VARIABLE => CompletionItemKind::Variable,
        lsp_types::CompletionItemKind::CLASS => CompletionItemKind::Class,
        lsp_types::CompletionItemKind::INTERFACE => CompletionItemKind::Interface,
        lsp_types::CompletionItemKind::MODULE => CompletionItemKind::Module,
        lsp_types::CompletionItemKind::PROPERTY => CompletionItemKind::Property,
        lsp_types::CompletionItemKind::KEYWORD => CompletionItemKind::Keyword,
        lsp_types::CompletionItemKind::SNIPPET => CompletionItemKind::Snippet,
        lsp_types::CompletionItemKind::STRUCT => CompletionItemKind::Struct,
        lsp_types::CompletionItemKind::CONSTANT => CompletionItemKind::Constant,
        _ => CompletionItemKind::Text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // BUILTIN_SERVERS tests

    #[test]
    fn test_builtin_servers_count() {
        assert_eq!(BUILTIN_SERVERS.len(), 5);
    }

    #[test]
    fn test_builtin_servers_rust_analyzer() {
        let rust = BUILTIN_SERVERS.iter().find(|(name, _, _, _, _)| *name == "rust-analyzer");
        assert!(rust.is_some());
        let (name, cmd, args, exts, roots) = rust.unwrap();
        assert_eq!(*name, "rust-analyzer");
        assert_eq!(*cmd, "rust-analyzer");
        assert!(args.is_empty());
        assert!(exts.contains(&"rs"));
        assert!(roots.contains(&"Cargo.toml"));
    }

    #[test]
    fn test_builtin_servers_pyright() {
        let pyright = BUILTIN_SERVERS.iter().find(|(name, _, _, _, _)| *name == "pyright");
        assert!(pyright.is_some());
        let (name, cmd, args, exts, roots) = pyright.unwrap();
        assert_eq!(*name, "pyright");
        assert_eq!(*cmd, "pyright-langserver");
        assert!(args.contains(&"--stdio"));
        assert!(exts.contains(&"py"));
        assert!(exts.contains(&"pyi"));
        assert!(roots.contains(&"pyproject.toml"));
    }

    #[test]
    fn test_builtin_servers_typescript() {
        let ts = BUILTIN_SERVERS
            .iter()
            .find(|(name, _, _, _, _)| *name == "typescript-language-server");
        assert!(ts.is_some());
        let (_, _, args, exts, roots) = ts.unwrap();
        assert!(args.contains(&"--stdio"));
        assert!(exts.contains(&"ts"));
        assert!(exts.contains(&"tsx"));
        assert!(exts.contains(&"js"));
        assert!(exts.contains(&"jsx"));
        assert!(roots.contains(&"package.json"));
    }

    #[test]
    fn test_builtin_servers_clangd() {
        let clangd = BUILTIN_SERVERS.iter().find(|(name, _, _, _, _)| *name == "clangd");
        assert!(clangd.is_some());
        let (_, cmd, args, exts, roots) = clangd.unwrap();
        assert_eq!(*cmd, "clangd");
        assert!(args.is_empty());
        assert!(exts.contains(&"c"));
        assert!(exts.contains(&"cpp"));
        assert!(exts.contains(&"h"));
        assert!(roots.contains(&"compile_commands.json"));
    }

    #[test]
    fn test_builtin_servers_gopls() {
        let gopls = BUILTIN_SERVERS.iter().find(|(name, _, _, _, _)| *name == "gopls");
        assert!(gopls.is_some());
        let (_, cmd, args, exts, roots) = gopls.unwrap();
        assert_eq!(*cmd, "gopls");
        assert!(args.is_empty());
        assert!(exts.contains(&"go"));
        assert!(roots.contains(&"go.mod"));
    }

    // default_configs tests

    #[test]
    fn test_default_configs_count() {
        let configs = default_configs();
        assert_eq!(configs.len(), 5);
    }

    #[test]
    fn test_default_configs_rust() {
        let configs = default_configs();
        let rust = configs.iter().find(|c| c.name == "rust-analyzer");
        assert!(rust.is_some());
        let rust = rust.unwrap();
        assert_eq!(rust.command, "rust-analyzer");
        assert!(rust.file_extensions.contains(&"rs".to_string()));
    }

    #[test]
    fn test_default_configs_python() {
        let configs = default_configs();
        let py = configs.iter().find(|c| c.name == "pyright");
        assert!(py.is_some());
        let py = py.unwrap();
        assert_eq!(py.command, "pyright-langserver");
        assert!(py.args.contains(&"--stdio".to_string()));
    }

    // GenericProvider tests

    #[test]
    fn test_generic_provider_new() {
        let config = ServerConfig::new("test-server", "test-cmd")
            .with_extensions(vec!["test"]);
        let provider = GenericProvider::new(config);
        assert_eq!(provider.name(), "test-server");
    }

    #[test]
    fn test_generic_provider_name() {
        let config = ServerConfig::new("my-provider", "cmd").with_extensions(vec!["ext"]);
        let provider = GenericProvider::new(config);
        assert_eq!(provider.name(), "my-provider");
    }

    #[test]
    fn test_generic_provider_extensions() {
        let config = ServerConfig::new("test", "cmd").with_extensions(vec!["rs", "rlib"]);
        let provider = GenericProvider::new(config);
        assert_eq!(provider.extensions().len(), 2);
        assert!(provider.extensions().contains(&"rs".to_string()));
        assert!(provider.extensions().contains(&"rlib".to_string()));
    }

    #[test]
    fn test_generic_provider_not_running_initially() {
        let config = ServerConfig::new("test", "cmd").with_extensions(vec!["test"]);
        let provider = GenericProvider::new(config);
        assert!(!provider.is_running());
    }

    #[test]
    fn test_generic_provider_file_to_uri() {
        let uri = GenericProvider::file_to_uri(Path::new("/home/user/test.rs"));
        assert_eq!(uri, "file:///home/user/test.rs");
    }

    #[test]
    fn test_generic_provider_file_to_uri_windows_style() {
        // Test relative path
        let uri = GenericProvider::file_to_uri(Path::new("test.rs"));
        assert!(uri.starts_with("file://"));
        assert!(uri.ends_with("test.rs"));
    }

    // convert_completion_kind tests

    #[test]
    fn test_convert_completion_kind_text() {
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::TEXT),
            CompletionItemKind::Text
        );
    }

    #[test]
    fn test_convert_completion_kind_method() {
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::METHOD),
            CompletionItemKind::Method
        );
    }

    #[test]
    fn test_convert_completion_kind_function() {
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::FUNCTION),
            CompletionItemKind::Function
        );
    }

    #[test]
    fn test_convert_completion_kind_constructor() {
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::CONSTRUCTOR),
            CompletionItemKind::Constructor
        );
    }

    #[test]
    fn test_convert_completion_kind_field() {
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::FIELD),
            CompletionItemKind::Field
        );
    }

    #[test]
    fn test_convert_completion_kind_variable() {
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::VARIABLE),
            CompletionItemKind::Variable
        );
    }

    #[test]
    fn test_convert_completion_kind_class() {
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::CLASS),
            CompletionItemKind::Class
        );
    }

    #[test]
    fn test_convert_completion_kind_interface() {
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::INTERFACE),
            CompletionItemKind::Interface
        );
    }

    #[test]
    fn test_convert_completion_kind_module() {
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::MODULE),
            CompletionItemKind::Module
        );
    }

    #[test]
    fn test_convert_completion_kind_property() {
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::PROPERTY),
            CompletionItemKind::Property
        );
    }

    #[test]
    fn test_convert_completion_kind_keyword() {
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::KEYWORD),
            CompletionItemKind::Keyword
        );
    }

    #[test]
    fn test_convert_completion_kind_snippet() {
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::SNIPPET),
            CompletionItemKind::Snippet
        );
    }

    #[test]
    fn test_convert_completion_kind_struct() {
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::STRUCT),
            CompletionItemKind::Struct
        );
    }

    #[test]
    fn test_convert_completion_kind_constant() {
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::CONSTANT),
            CompletionItemKind::Constant
        );
    }

    #[test]
    fn test_convert_completion_kind_fallback() {
        // Test unknown kind falls back to Text
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::UNIT),
            CompletionItemKind::Text
        );
        assert_eq!(
            convert_completion_kind(lsp_types::CompletionItemKind::COLOR),
            CompletionItemKind::Text
        );
    }

    // GenericProvider async tests

    #[tokio::test]
    async fn test_generic_provider_start_nonexistent() {
        let config = ServerConfig::new("test", "nonexistent-server-xyz").with_extensions(vec!["test"]);
        let mut provider = GenericProvider::new(config);
        let result = provider.start().await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_generic_provider_get_diagnostics_empty() {
        let config = ServerConfig::new("test", "cmd").with_extensions(vec!["test"]);
        let provider = GenericProvider::new(config);
        let diags = provider.get_diagnostics("file:///test.rs").await;
        assert!(diags.is_empty());
    }
}
