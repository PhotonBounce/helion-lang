use std::path::Path;
use clap::{Parser as ClapParser, Subcommand};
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
    /// Run the REPL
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
    let cli = Cli::parse();

    match cli.command {
        Commands::Compile { file, stage, output } => {
            compile(&file, stage.into(), output.as_deref());
        }
        Commands::Repl => {
            run_repl();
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
        Commands::Version => {
            println!("Helion Compiler {}", VERSION);
            println!("A next-generation systems programming language");
            println!("Features: AI-native, formally verified, distributed-by-design");
        }
    }
}

fn compile(file: &str, stage: Stage, _output: Option<&str>) {
    let path = Path::new(file);
    if !path.exists() {
        eprintln!("Error: File '{}' not found", file);
        std::process::exit(1);
    }

    println!("Compiling '{}'...", file);
    
    match compile_file(path, stage) {
        Ok(result) => {
            if result.success {
                println!("✓ Compilation successful (stage: {:?})", result.stage);
            } else {
                println!("✗ Compilation failed with errors:");
                for msg in &result.messages {
                    println!("  {:?}", msg);
                }
            }
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

fn run_repl() {
    println!("Helion v{} REPL", VERSION);
    println!("Type ':quit' to exit, ':help' for commands");
    
    // Simple REPL loop
    loop {
        print!("helion> ");
        use std::io::{self, Write};
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            break;
        }
        
        let input = input.trim();
        if input == ":quit" || input == ":q" {
            break;
        }
        if input == ":help" || input == ":h" {
            println!("Commands:");
            println!("  :quit, :q    Exit the REPL");
            println!("  :help, :h    Show this help");
            println!("  :type <expr> Show the type of an expression");
            println!("  :intent <desc> Generate code from intent");
            continue;
        }
        if input.is_empty() {
            continue;
        }
        
        println!("// TODO: Evaluate expression in REPL");
        println!("// Parsed: {}", input);
    }
    
    println!("Goodbye!");
}
