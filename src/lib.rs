//! Helion Programming Language Compiler
//!
//! A next-generation systems programming language integrating:
//! - Quantitative Type Theory (dependent + linear types)
//! - Algebraic effects
//! - AI-native primitives (LLM integration, semantic search)
//! - Distributed-by-design concurrency
//! - Formal verification via refinement types
//!
//! This is the bootstrap compiler implementation.

pub mod ast;
pub mod codegen;
pub mod lexer;
pub mod lsp;
pub mod parser;
pub mod repl;
pub mod token;
pub mod typecheck;

use std::path::Path;

/// Compilation pipeline stages
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stage {
    Lex,
    Parse,
    Typecheck,
    Lower,
    Codegen,
}

/// Compilation result
#[derive(Debug)]
pub struct CompilationResult {
    pub stage: Stage,
    pub success: bool,
    pub messages: Vec<CompilerMessage>,
}

/// Compiler message (error, warning, or info)
#[derive(Debug, Clone)]
pub enum CompilerMessage {
    Error { span: Span, message: String },
    Warning { span: Span, message: String },
    Info { span: Span, message: String },
    AiSuggestion { span: Span, suggestion: String, confidence: f32 },
}

/// Source code span for error reporting
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

impl Span {
    pub fn new(start: usize, end: usize, line: usize, column: usize) -> Self {
        Self { start, end, line, column }
    }

    pub fn merge(&self, other: &Span) -> Span {
        Span {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
            line: self.line,
            column: self.column,
        }
    }
}

/// Compile a Helion source file
pub fn compile_file(path: &Path, stage: Stage) -> Result<CompilationResult, Box<dyn std::error::Error>> {
    let source = std::fs::read_to_string(path)?;
    compile_source(&source, stage)
}

/// Compile Helion source code
pub fn compile_source(source: &str, stage: Stage) -> Result<CompilationResult, Box<dyn std::error::Error>> {
    let mut messages = Vec::new();

    // Stage 1: Lexing
    let tokens = match lexer::lex(source, &mut messages) {
        Ok(t) => t,
        Err(_e) => {
            return Ok(CompilationResult { stage: Stage::Lex, success: false, messages });
        }
    };
    if stage == Stage::Lex {
        return Ok(CompilationResult { stage, success: messages.is_empty(), messages });
    }

    // Stage 2: Parsing
    let ast = match parser::parse(&tokens, &mut messages) {
        Ok(a) => a,
        Err(_e) => {
            return Ok(CompilationResult { stage: Stage::Parse, success: false, messages });
        }
    };
    if stage == Stage::Parse {
        return Ok(CompilationResult { stage, success: messages.is_empty(), messages });
    }

    // Stage 3: Type checking
    let _typed_ast = match typecheck::check(&ast, &mut messages) {
        Ok(t) => t,
        Err(_e) => {
            return Ok(CompilationResult { stage: Stage::Typecheck, success: false, messages });
        }
    };
    if stage == Stage::Typecheck {
        return Ok(CompilationResult { stage, success: messages.is_empty(), messages });
    }

    // Stage 4: Lowering (TODO)
    // Stage 5: Codegen (TODO)

    Ok(CompilationResult {
        stage: Stage::Codegen,
        success: messages.is_empty(),
        messages,
    })
}

/// Helion compiler version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
