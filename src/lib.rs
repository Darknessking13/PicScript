//! PicScript - A declarative language for programmatic image creation
//!
//! # Example
//! ```text
//! image width=800 height=600 background=#ffffff
//!
//! layer "background":
//!     rect x=0 y=0 width=800 height=600 fill=#0000ff
//!
//! layer "shapes":
//!     circle x=400 y=300 radius=50 fill=#ff0000
//!
//! save "output.png"
//! ```

pub mod error;
pub mod interpreter;
pub mod lexer;
pub mod output;
pub mod parser;
pub mod renderer;

pub use error::{PicScriptError, Result};
pub use interpreter::Interpreter;
pub use lexer::Lexer;
pub use parser::Parser;
pub use renderer::Renderer;

/// Compile and render a PicScript source file
pub fn compile(source: &str, base_path: Option<&str>) -> Result<()> {
    // Lexical analysis
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize()?;

    // Parsing
    let mut parser = Parser::new(tokens);
    let program = parser.parse()?;

    // Interpretation
    let mut interpreter = if let Some(path) = base_path {
        Interpreter::new().with_base_path(path)
    } else {
        Interpreter::new()
    };
    let commands = interpreter.evaluate(&program)?;

    // Rendering
    let mut renderer = if let Some(path) = base_path {
        Renderer::default().with_base_path(path)
    } else {
        Renderer::default()
    };
    renderer.render(&commands)?;

    Ok(())
}
