//! PicScript CLI - A declarative language for programmatic image creation

use clap::Parser as ClapParser;
use picscript::{Interpreter, Lexer, Parser, Renderer};
use std::path::Path;
use std::process;

#[derive(ClapParser, Debug)]
#[command(name = "picscript")]
#[command(author = "PicScript Team")]
#[command(version = "1.0.0")]
#[command(about = "A declarative language for programmatic image creation", long_about = None)]
struct Args {
    /// Input .psc file to compile
    #[arg(required = true)]
    input: String,

    /// Output file (overrides save statements in script)
    #[arg(short, long)]
    output: Option<String>,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Parse only (don't render)
    #[arg(long)]
    parse_only: bool,

    /// Show generated tokens
    #[arg(long)]
    show_tokens: bool,

    /// Show parsed AST
    #[arg(long)]
    show_ast: bool,
}

fn main() {
    let args = Args::parse();

    if args.verbose {
        println!("PicScript v1.0.0");
        println!("Processing: {}", args.input);
    }

    // Read input file
    let source = match std::fs::read_to_string(&args.input) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error reading file '{}': {}", args.input, e);
            process::exit(1);
        }
    };

    let input_path = Path::new(&args.input);
    let base_path = input_path.to_str();

    // Tokenize
    let mut lexer = Lexer::new(&source);
    let tokens = match lexer.tokenize() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Lexer error: {}", e);
            process::exit(1);
        }
    };

    if args.show_tokens {
        println!("\n=== Tokens ===");
        for token in &tokens {
            println!("{:?}", token);
        }
        println!();
    }

    // Parse
    let mut parser = Parser::new(tokens);
    let program = match parser.parse() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Parser error: {}", e);
            process::exit(1);
        }
    };

    if args.show_ast {
        println!("\n=== AST ===");
        println!("{:#?}", program);
        println!();
    }

    if args.parse_only {
        println!("Parse completed successfully.");
        return;
    }

    // Interpret
    let mut interpreter = if let Some(path) = base_path {
        Interpreter::new().with_base_path(path)
    } else {
        Interpreter::new()
    };

    let commands = match interpreter.evaluate(&program) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Runtime error: {}", e);
            process::exit(1);
        }
    };

    if args.verbose {
        println!("Generated {} render commands", commands.len());
    }

    // Render
    let mut renderer = if let Some(path) = base_path {
        Renderer::default().with_base_path(path)
    } else {
        Renderer::default()
    };

    if let Err(e) = renderer.render(&commands) {
        eprintln!("Render error: {}", e);
        process::exit(1);
    }

    // If output override specified, save to that file
    if let Some(output_path) = &args.output {
        let canvas = renderer.get_canvas();
        if let Err(e) = canvas.save(output_path) {
            eprintln!("Error saving output to '{}': {}", output_path, e);
            process::exit(1);
        }
        println!("Saved output to: {}", output_path);
    }

    if args.verbose {
        println!("Done!");
    }
}
