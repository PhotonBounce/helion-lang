use crate::{
    ast::Module, lexer, parser, typecheck, CompilerMessage, Span, VERSION,
};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types::*;
use tower_lsp::{Client, LanguageServer, LspService, Server};

/// A tracked document in the LSP server
#[derive(Debug, Clone)]
pub struct Document {
    pub text: String,
    pub ast: Option<Module>,
    pub errors: Vec<CompilerMessage>,
}

/// Helion Language Server implementation
#[derive(Debug)]
pub struct HelionLanguageServer {
    client: Client,
    documents: Arc<Mutex<HashMap<Url, Document>>>,
}

impl HelionLanguageServer {
    fn new(client: Client) -> Self {
        Self {
            client,
            documents: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn parse_document(&self, text: &str, errors: &mut Vec<CompilerMessage>) -> Option<Module> {
        let tokens = lexer::lex(text, errors).ok()?;
        parser::parse(&tokens, errors).ok()
    }

    async fn publish_diagnostics(&self, uri: &Url) {
        let docs = self.documents.lock().await;
        if let Some(doc) = docs.get(uri) {
            let diagnostics = self.errors_to_diagnostics(&doc.errors);
            drop(docs); // release lock before await
            self.client
                .publish_diagnostics(uri.clone(), diagnostics, None)
                .await;
        }
    }

    fn errors_to_diagnostics(&self, errors: &[CompilerMessage]) -> Vec<Diagnostic> {
        errors
            .iter()
            .map(|msg| {
                let (message, severity, span) = match msg {
                    CompilerMessage::Error {
                        span,
                        message,
                    } => (message.clone(), Some(DiagnosticSeverity::ERROR), span),
                    CompilerMessage::Warning {
                        span,
                        message,
                    } => (message.clone(), Some(DiagnosticSeverity::WARNING), span),
                    CompilerMessage::Info {
                        span,
                        message,
                    } => (message.clone(), Some(DiagnosticSeverity::INFORMATION), span),
                    CompilerMessage::AiSuggestion {
                        span,
                        suggestion,
                        ..
                    } => (suggestion.clone(), Some(DiagnosticSeverity::HINT), span),
                };
                Diagnostic {
                    range: span_to_range(span),
                    message,
                    severity,
                    source: Some("helion".to_string()),
                    ..Default::default()
                }
            })
            .collect()
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for HelionLanguageServer {
    async fn initialize(&self, _: InitializeParams) -> Result<InitializeResult> {
        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                definition_provider: Some(OneOf::Left(true)),
                completion_provider: Some(CompletionOptions {
                    trigger_characters: Some(vec![
                        ":".to_string(),
                        ".".to_string(),
                        "(".to_string(),
                    ]),
                    ..Default::default()
                }),
                diagnostic_provider: Some(DiagnosticServerCapabilities::Options(
                    DiagnosticOptions {
                        identifier: Some("helion".to_string()),
                        inter_file_dependencies: false,
                        workspace_diagnostics: false,
                    },
                )),
                ..Default::default()
            },
            server_info: Some(ServerInfo {
                name: "Helion Language Server".to_string(),
                version: Some(VERSION.to_string()),
            }),
            ..Default::default()
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        self.client
            .log_message(MessageType::INFO, "Helion LSP server initialized")
            .await;
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let mut docs = self.documents.lock().await;
        let mut errors = Vec::new();
        let text = params.text_document.text.clone();
        let ast = self.parse_document(&text, &mut errors);
        docs.insert(
            params.text_document.uri.clone(),
            Document {
                text,
                ast,
                errors,
            },
        );
        drop(docs);
        self.publish_diagnostics(&params.text_document.uri).await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let mut docs = self.documents.lock().await;
        if let Some(doc) = docs.get_mut(&params.text_document.uri) {
            for change in params.content_changes {
                doc.text = change.text.clone();
            }
            let mut errors = Vec::new();
            doc.ast = self.parse_document(&doc.text, &mut errors);
            doc.errors = errors;
        }
        drop(docs);
        self.publish_diagnostics(&params.text_document.uri).await;
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        let mut docs = self.documents.lock().await;
        docs.remove(&params.text_document.uri);
    }

    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        let docs = self.documents.lock().await;
        let uri = &params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;

        if docs.get(uri).is_some() {
            // Basic hover response - would need symbol lookup for real info
            return Ok(Some(Hover {
                contents: HoverContents::Scalar(MarkedString::String(format!(
                    "Helion language construct at line {}, column {}",
                    position.line + 1,
                    position.character + 1
                ))),
                range: None,
            }));
        }
        Ok(None)
    }

    async fn goto_definition(
        &self,
        params: GotoDefinitionParams,
    ) -> Result<Option<GotoDefinitionResponse>> {
        let docs = self.documents.lock().await;
        let uri = &params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;

        if let Some(_doc) = docs.get(uri) {
            // Basic same-file definition (placeholder implementation)
            // Real implementation would look up the symbol in the AST
            let loc = Location {
                uri: uri.clone(),
                range: Range {
                    start: Position {
                        line: position.line,
                        character: 0,
                    },
                    end: Position {
                        line: position.line,
                        character: 10,
                    },
                },
            };
            return Ok(Some(GotoDefinitionResponse::Scalar(loc)));
        }
        Ok(None)
    }

    async fn completion(&self, _params: CompletionParams) -> Result<Option<CompletionResponse>> {
        let keywords = vec![
            "fn", "let", "var", "if", "else", "match", "loop", "while", "for",
            "return", "break", "continue", "struct", "enum", "trait", "impl",
            "type", "where", "const", "mut", "ref", "move", "async", "await",
            "spawn", "effect", "handle", "perform", "unsafe", "verified", "import",
            "export", "pub", "module", "actor", "intent", "package", "private",
            "internal", "linear", "affine", "owned", "shared", "unique", "borrow",
            "node", "process", "distributed", "par", "send", "recv", "live", "hot",
            "trace", "rewind", "snapshot", "reactive", "stream", "signal",
        ];

        let items: Vec<CompletionItem> = keywords
            .iter()
            .map(|k| CompletionItem {
                label: k.to_string(),
                kind: Some(CompletionItemKind::KEYWORD),
                detail: Some("Helion keyword".to_string()),
                ..Default::default()
            })
            .collect();

        Ok(Some(CompletionResponse::Array(items)))
    }

    async fn diagnostic(
        &self,
        params: DocumentDiagnosticParams,
    ) -> Result<DocumentDiagnosticReportResult> {
        let docs = self.documents.lock().await;
        let uri = &params.text_document.uri;

        if let Some(doc) = docs.get(uri) {
            let diagnostics = self.errors_to_diagnostics(&doc.errors);
            return Ok(DocumentDiagnosticReportResult::Report(
                DocumentDiagnosticReport::Full(RelatedFullDocumentDiagnosticReport {
                    related_documents: None,
                    full_document_diagnostic_report: FullDocumentDiagnosticReport {
                        result_id: None,
                        items: diagnostics,
                    },
                }),
            ));
        }

        Ok(DocumentDiagnosticReportResult::Report(
            DocumentDiagnosticReport::Full(RelatedFullDocumentDiagnosticReport {
                related_documents: None,
                full_document_diagnostic_report: FullDocumentDiagnosticReport {
                    result_id: None,
                    items: vec![],
                },
            }),
        ))
    }
}

fn span_to_range(span: &Span) -> Range {
    Range {
        start: Position {
            line: (span.line.saturating_sub(1)) as u32,
            character: (span.column.saturating_sub(1)) as u32,
        },
        end: Position {
            line: (span.line.saturating_sub(1)) as u32,
            character: (span.column.saturating_sub(1) + span.end.saturating_sub(span.start)) as u32,
        },
    }
}

/// Run the LSP server over stdin/stdout
pub async fn run_server() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, socket) = LspService::new(|client| HelionLanguageServer::new(client));
    Server::new(stdin, stdout, socket).serve(service).await;
}
