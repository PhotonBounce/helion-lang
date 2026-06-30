use crate::{
    ast::{Decl, Expr, Literal, Module, Pattern, Stmt},
    lexer, parser, typecheck,
    CompilerMessage, Span, Token, VERSION,
};
use colored::Colorize;
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;
use std::collections::HashMap;
use std::error::Error;
use std::fmt;

/// Result of evaluating a REPL expression
#[derive(Debug, Clone)]
pub struct EvalResult {
    pub value: String,
    pub ty: String,
}

/// Errors that can occur in the REPL
#[derive(Debug, Clone)]
pub enum ReplError {
    ParseError(String),
    TypeError(String),
    EvalError(String),
    UnknownCommand(String),
    IoError(String),
    MissingArgument(String),
}

impl fmt::Display for ReplError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReplError::ParseError(s) => write!(f, "Parse error: {}", s),
            ReplError::TypeError(s) => write!(f, "Type error: {}", s),
            ReplError::EvalError(s) => write!(f, "Eval error: {}", s),
            ReplError::UnknownCommand(s) => write!(f, "Unknown command: {}", s),
            ReplError::IoError(s) => write!(f, "IO error: {}", s),
            ReplError::MissingArgument(s) => write!(f, "Missing argument: {}", s),
        }
    }
}

impl Error for ReplError {}

/// REPL session state
pub struct Session {
    variables: HashMap<String, (String, String)>, // name -> (type, value)
    modules: Vec<String>,
}

impl Session {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
            modules: Vec::new(),
        }
    }
}

/// Helion Read-Eval-Print Loop
pub struct Repl {
    history: Vec<String>,
    session: Session,
}

impl Repl {
    pub fn new() -> Self {
        Self {
            history: Vec::new(),
            session: Session::new(),
        }
    }

    pub fn run(&mut self) -> Result<(), Box<dyn Error>> {
        let mut rl = DefaultEditor::new()?;

        println!("{}", format!("Helion REPL v{}", VERSION).bright_cyan().bold());
        println!(
            "Type {} for help, {} to exit",
            ":help".bright_green(),
            ":quit".bright_green()
        );

        let mut multiline_buffer = String::new();
        let mut in_multiline = false;

        loop {
            let prompt = if in_multiline {
                "   ... ".bright_black().to_string()
            } else {
                "helion> ".bright_cyan().bold().to_string()
            };

            match rl.readline(&prompt) {
                Ok(line) => {
                    let trimmed = line.trim();

                    // Handle Ctrl+C cancellation during multi-line
                    if trimmed == "!cancel" && in_multiline {
                        in_multiline = false;
                        multiline_buffer.clear();
                        println!("{}", "Canceled multi-line input".yellow());
                        continue;
                    }

                    // Command handling (only in single-line mode)
                    if !in_multiline && trimmed.starts_with(':') {
                        let _ = rl.add_history_entry(line.as_str());
                        self.history.push(line.clone());
                        if let Err(e) = self.run_command(trimmed) {
                            if matches!(e, ReplError::UnknownCommand(ref cmd) if cmd == "quit") {
                                break;
                            }
                            eprintln!("{}", format!("{}", e).red());
                        }
                        continue;
                    }

                    // Multi-line detection: lines ending with { or ; start multi-line
                    if !in_multiline && (trimmed.ends_with('{') || trimmed.ends_with(';')) {
                        multiline_buffer.push_str(&line);
                        multiline_buffer.push('\n');
                        in_multiline = true;
                        continue;
                    }

                    if in_multiline {
                        multiline_buffer.push_str(&line);
                        multiline_buffer.push('\n');
                        // End multi-line if the line contains a closing brace
                        if trimmed.contains('}') {
                            in_multiline = false;
                            let input = multiline_buffer.clone();
                            multiline_buffer.clear();
                            let _ = rl.add_history_entry(input.trim());
                            self.history.push(input.trim().to_string());
                            if let Err(e) = self.evaluate(&input) {
                                eprintln!("{}", format!("{}", e).red());
                            } else {
                                println!("{}", "ok".bright_green());
                            }
                        }
                        continue;
                    }

                    if !trimmed.is_empty() {
                        let _ = rl.add_history_entry(line.as_str());
                        self.history.push(line.clone());
                        if let Err(e) = self.evaluate(&line) {
                            eprintln!("{}", format!("{}", e).red());
                        } else {
                            println!("{}", "ok".bright_green());
                        }
                    }
                }
                Err(ReadlineError::Interrupted) => {
                    if in_multiline {
                        in_multiline = false;
                        multiline_buffer.clear();
                        println!("{}", "Canceled multi-line input".yellow());
                        continue;
                    }
                    break;
                }
                Err(ReadlineError::Eof) => break,
                Err(err) => {
                    eprintln!("{}", format!("Error: {:?}", err).red());
                    break;
                }
            }
        }

        println!("{}", "Goodbye!".bright_cyan());
        Ok(())
    }

    fn run_command(&mut self, input: &str) -> Result<(), ReplError> {
        let parts: Vec<&str> = input.splitn(2, ' ').collect();
        let cmd = parts[0];
        let arg = parts.get(1).copied();

        match cmd {
            ":quit" | ":q" => Err(ReplError::UnknownCommand("quit".to_string())),
            ":help" | ":h" => {
                self.print_help();
                Ok(())
            }
            ":type" => {
                let expr = arg.ok_or_else(|| ReplError::MissingArgument(
                    ":type requires an expression".to_string(),
                ))?;
                match self.show_type(expr) {
                    Ok(ty) => {
                        println!("{} {}", "Type:".bright_yellow().bold(), ty);
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            ":ast" => {
                let expr = arg.ok_or_else(|| ReplError::MissingArgument(
                    ":ast requires an expression".to_string(),
                ))?;
                match self.show_ast(expr) {
                    Ok(ast) => {
                        println!("{}", ast);
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            ":tokens" => {
                let expr = arg.ok_or_else(|| ReplError::MissingArgument(
                    ":tokens requires an expression".to_string(),
                ))?;
                match self.show_tokens(expr) {
                    Ok(tokens) => {
                        println!("{}", tokens);
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            ":intent" => {
                let desc = arg.ok_or_else(|| ReplError::MissingArgument(
                    ":intent requires a description".to_string(),
                ))?;
                println!(
                    "{}",
                    format!("// Generated from intent: {}", desc).bright_black()
                );
                println!("{}", "// TODO: AI code generation".bright_black());
                Ok(())
            }
            ":load" => {
                let file = arg.ok_or_else(|| ReplError::MissingArgument(
                    ":load requires a file path".to_string(),
                ))?;
                match std::fs::read_to_string(file) {
                    Ok(content) => {
                        println!("{}", format!("Loaded: {}", file).green());
                        self.session.modules.push(file.to_string());
                        if let Err(e) = self.evaluate(&content) {
                            return Err(e);
                        }
                        Ok(())
                    }
                    Err(e) => Err(ReplError::IoError(e.to_string())),
                }
            }
            ":modules" => {
                println!("{}", "Loaded modules:".bright_yellow().bold());
                if self.session.modules.is_empty() {
                    println!("  {}", "(none)".bright_black());
                } else {
                    for m in &self.session.modules {
                        println!("  {}", m.bright_cyan());
                    }
                }
                Ok(())
            }
            _ => Err(ReplError::UnknownCommand(cmd.to_string())),
        }
    }

    fn print_help(&self) {
        println!("{}", "Helion REPL Commands".bright_cyan().bold());
        println!(
            "  {:14} {}",
            ":quit, :q".bright_green(),
            "Exit the REPL"
        );
        println!(
            "  {:14} {}",
            ":help, :h".bright_green(),
            "Show this help"
        );
        println!(
            "  {:14} {}",
            ":type <expr>".bright_green(),
            "Show the type of an expression"
        );
        println!(
            "  {:14} {}",
            ":ast <expr>".bright_green(),
            "Show the AST of an expression"
        );
        println!(
            "  {:14} {}",
            ":tokens <expr>".bright_green(),
            "Show lexer tokens"
        );
        println!(
            "  {:14} {}",
            ":intent <desc>".bright_green(),
            "Generate code from intent"
        );
        println!(
            "  {:14} {}",
            ":load <file>".bright_green(),
            "Load a file into REPL session"
        );
        println!(
            "  {:14} {}",
            ":modules".bright_green(),
            "List loaded modules"
        );
        println!();
        println!("{}", "Multi-line input:".bright_yellow().bold());
        println!(
            "  Expressions ending with {} or {} start multi-line mode",
            "{".bright_yellow(),
            ";".bright_yellow()
        );
        println!("  End with {} or type {} to cancel", "}".bright_yellow(), "!cancel".bright_red());
    }

    pub fn evaluate(&mut self, input: &str) -> Result<EvalResult, ReplError> {
        let mut messages = Vec::new();
        let tokens = lexer::lex(input, &mut messages)
            .map_err(|e| ReplError::ParseError(format_messages(&e)))?;
        let ast = parser::parse(&tokens, &mut messages)
            .map_err(|e| ReplError::ParseError(format_messages(&e)))?;
        let typed = typecheck::check(&ast, &mut messages)
            .map_err(|e| ReplError::TypeError(format_messages(&e)))?;

        Ok(EvalResult {
            value: format!("{:?}", ast),
            ty: format!("{:?}", typed),
        })
    }

    pub fn show_tokens(&self, input: &str) -> Result<String, ReplError> {
        let mut messages = Vec::new();
        let tokens = lexer::lex(input, &mut messages)
            .map_err(|e| ReplError::ParseError(format_messages(&e)))?;

        let mut result = String::new();
        for (token, span) in tokens {
            let colored = match &token {
                Token::Fn | Token::Let | Token::Var | Token::If | Token::Else
                | Token::Return | Token::Struct | Token::Enum | Token::Trait
                | Token::Impl | Token::Match | Token::Loop | Token::While
                | Token::For | Token::Break | Token::Continue | Token::Async
                | Token::Await | Token::Spawn | Token::Effect | Token::Handle
                | Token::Perform | Token::Unsafe | Token::Verified | Token::Const
                | Token::Mut | Token::Ref | Token::Move | Token::Module
                | Token::Import | Token::Export | Token::Pub | Token::Actor
                | Token::Intent | Token::Type | Token::Where => {
                    token.to_string().bright_magenta().to_string()
                }
                Token::Int(_) | Token::Float(_) | Token::Bool(_) | Token::Unit => {
                    token.to_string().bright_cyan().to_string()
                }
                Token::String(_) => {
                    token.to_string().bright_green().to_string()
                }
                Token::Ident(_) => {
                    token.to_string().bright_white().to_string()
                }
                Token::Comment(_) => {
                    token.to_string().bright_black().to_string()
                }
                _ => token.to_string().bright_yellow().to_string(),
            };
            result.push_str(&format!(
                "{} {:24} {}\n",
                format!("[{:3}:{:3}]", span.line, span.column).bright_black(),
                colored,
                format!("({:?})", std::mem::discriminant(&token)).bright_black()
            ));
        }
        Ok(result)
    }

    pub fn show_ast(&self, input: &str) -> Result<String, ReplError> {
        let mut messages = Vec::new();
        let tokens = lexer::lex(input, &mut messages)
            .map_err(|e| ReplError::ParseError(format_messages(&e)))?;
        let ast = parser::parse(&tokens, &mut messages)
            .map_err(|e| ReplError::ParseError(format_messages(&e)))?;

        Ok(format!("{:#?}", ast))
    }

    pub fn show_type(&self, input: &str) -> Result<String, ReplError> {
        let mut messages = Vec::new();
        let tokens = lexer::lex(input, &mut messages)
            .map_err(|e| ReplError::ParseError(format_messages(&e)))?;
        let ast = parser::parse(&tokens, &mut messages)
            .map_err(|e| ReplError::ParseError(format_messages(&e)))?;
        let typed = typecheck::check(&ast, &mut messages)
            .map_err(|e| ReplError::TypeError(format_messages(&e)))?;

        Ok(format!("{:#?}", typed))
    }
}

fn format_messages(messages: &[CompilerMessage]) -> String {
    messages
        .iter()
        .map(|m| format!("{:?}", m))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_repl_new() {
        let repl = Repl::new();
        assert!(repl.history.is_empty());
    }

    #[test]
    fn test_show_tokens() {
        let repl = Repl::new();
        let result = repl.show_tokens("let x = 42");
        assert!(result.is_ok());
        let text = result.unwrap();
        assert!(text.contains("let"));
        assert!(text.contains("42"));
    }

    #[test]
    fn test_show_ast() {
        let repl = Repl::new();
        let result = repl.show_ast("fn main() {}");
        assert!(result.is_ok());
    }
}
