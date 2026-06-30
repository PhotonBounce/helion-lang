use std::path::Path;
use clap::{Parser as ClapParser, Subcommand};
use colored::Colorize;
use helion::{compile_file, Stage, VERSION};

#[derive(ClapParser)]
#[command(name = "helion")]
#[command(about = "Helion Programming Language Compiler")]
#[command(version = VERSION)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compile a Helion source file
    Compile {
        /// Source file to compile
        file: String,
        /// Compilation stage to stop at
        #[arg(short, long, value_enum, default_value = "codegen")]
        stage: CompileStage,
        /// Output file
        #[arg(short, long)]
        output: Option<String>,
    },
    /// Run the interactive REPL
    Repl,
    /// Check a file for errors without compiling
    Check {
        file: String,
    },
    /// Lex a file and print tokens
    Lex {
        file: String,
    },
    /// Parse a file and print AST
    Parse {
        file: String,
    },
    /// Start the Language Server Protocol (LSP) server
    Lsp,
    /// Format a Helion source file
    Format {
        file: String,
    },
    /// Generate documentation from a Helion source file
    Doc {
        file: String,
    },
    /// Run tests in a Helion source file
    Test {
        file: String,
    },
    /// Show version information
    Version,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum CompileStage {
    Lex,
    Parse,
    Typecheck,
    Codegen,
}

impl From<CompileStage> for Stage {
    fn from(stage: CompileStage) -> Self {
        match stage {
            CompileStage::Lex => Stage::Lex,
            CompileStage::Parse => Stage::Parse,
            CompileStage::Typecheck => Stage::Typecheck,
            CompileStage::Codegen => Stage::Codegen,
        }
    }
}

fn main() {
fn main() {
    // Enable colored output on Windows
    #[cfg(windows)]
    {
        colored::control::set_virtual_terminal(true).ok();
    }

    let cli = Cli::parse();

    match cli.command {
        Commands::Compile { file, stage, output } => {
            compile(&file, stage.into(), output.as_deref());
        }
        Commands::Repl => {
            if let Err(e) = run_repl() {
                eprintln!("{} {}", "REPL error:".bright_red().bold(), e);
                std::process::exit(1);
            }
        }
        Commands::Check { file } => {
            compile(&file, Stage::Typecheck, None);
        }
        Commands::Lex { file } => {
            compile(&file, Stage::Lex, None);
        }
        Commands::Parse { file } => {
            compile(&file, Stage::Parse, None);
        }
        Commands::Lsp => {
            run_lsp();
        }
        Commands::Format { file } => {
            format_file(&file);
        }
        Commands::Doc { file } => {
            generate_doc(&file);
        }
        Commands::Test { file } => {
            run_tests(&file);
        }
        Commands::Version => {
            println!("{} {}", "Helion Compiler".bright_cyan().bold(), VERSION.bright_cyan());
            println!("A next-generation systems programming language");
            println!("Features: AI-native, formally verified, distributed-by-design");
        }
    }
}

fn compile(file: &str, stage: Stage, _output: Option<&str>) {
    let path = Path::new(file);
    if !path.exists() {
        eprintln!("{} File '{}' not found", "Error:".bright_red().bold(), file.bright_yellow());
        std::process::exit(1);
    }

    println!("{} '{}'...", "Compiling".bright_blue().bold(), file.bright_cyan());

    match compile_file(path, stage) {
        Ok(result) => {
            if result.success {
                println!("{} Compilation successful (stage: {:?})", "✓".bright_green().bold(), result.stage);
            } else {
                println!("{} Compilation failed with errors:", "✗".bright_red().bold());
                for msg in &result.messages {
                    print_compiler_message(msg);
                }
            }
        }
        Err(e) => {
            eprintln!("{} {}", "Fatal error:".bright_red().bold(), e);
            std::process::exit(1);
        }
    }
}

fn print_compiler_message(msg: &helion::CompilerMessage) {
    match msg {
        helion::CompilerMessage::Error { span, message } => {
            eprintln!(
                "  {} {}:{} — {}",
                "error:".bright_red().bold(),
                span.line,
                span.column,
                message
            );
        }
        helion::CompilerMessage::Warning { span, message } => {
            eprintln!(
                "  {} {}:{} — {}",
                "warning:".bright_yellow().bold(),
                span.line,
                span.column,
                message
            );
        }
        helion::CompilerMessage::Info { span, message } => {
            eprintln!(
                "  {} {}:{} — {}",
                "info:".bright_blue().bold(),
                span.line,
                span.column,
                message
            );
        }
        helion::CompilerMessage::AiSuggestion { span, suggestion, confidence } => {
            eprintln!(
                "  {} {}:{} — {} (confidence: {:.1}%)",
                "suggestion:".bright_magenta().bold(),
                span.line,
                span.column,
                suggestion,
                confidence * 100.0
            );
        }
    }
}

fn run_repl() -> Result<(), Box<dyn std::error::Error>> {
    let mut repl = helion::repl::Repl::new();
    repl.run()
}

fn run_lsp() {
    println!("{} {}", "Starting Helion LSP server".bright_cyan().bold(), VERSION);
    println!("Communicating over stdin/stdout (JSON-RPC)");

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("{} Failed to create async runtime: {}", "Error:".bright_red().bold(), e);
            std::process::exit(1);
        }
    };

    rt.block_on(helion::lsp::run_server());
}

fn format_file(file: &str) {
    let path = Path::new(file);
    if !path.exists() {
        eprintln!("{} File '{}' not found", "Error:".bright_red().bold(), file.bright_yellow());
        std::process::exit(1);
    }

    println!("{} '{}'...", "Formatting".bright_blue().bold(), file.bright_cyan());
    match std::fs::read_to_string(path) {
        Ok(source) => {
            // TODO: Implement actual formatter
            println!("{}", "// Formatted output (placeholder):".bright_black());
            println!("{}", source);
        }
        Err(e) => {
            eprintln!("{} Failed to read file: {}", "Error:".bright_red().bold(), e);
            std::process::exit(1);
        }
    }
}

fn generate_doc(file: &str) {
    let path = Path::new(file);
    if !path.exists() {
        eprintln!("{} File '{}' not found", "Error:".bright_red().bold(), file.bright_yellow());
        std::process::exit(1);
    }

    println!("{} '{}'...", "Generating docs for".bright_blue().bold(), file.bright_cyan());
    match std::fs::read_to_string(path) {
        Ok(_source) => {
            // TODO: Implement actual doc generation
            println!("{}", "// Documentation generation (placeholder):".bright_black());
            println!("Module: {}\n", path.file_stem().unwrap().to_string_lossy());
            println!("  {}", "fn main() — Entry point".bright_green());
        }
        Err(e) => {
            eprintln!("{} Failed to read file: {}", "Error:".bright_red().bold(), e);
            std::process::exit(1);
        }
    }
}

fn run_tests(file: &str) {
    let path = Path::new(file);
    if !path.exists() {
        eprintln!("{} File '{}' not found", "Error:".bright_red().bold(), file.bright_yellow());
        std::process::exit(1);
    }

    println!("{} '{}'...", "Running tests in".bright_blue().bold(), file.bright_cyan());
    // TODO: Implement actual test runner
    println!("{}", "// Test runner (placeholder):".bright_black());
    println!("  {}", "0 tests found, 0 passed, 0 failed".bright_yellow());
}
