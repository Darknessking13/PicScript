//! AST node definitions for PicScript

use std::collections::HashMap;

/// Top-level program
#[derive(Debug, Clone)]
pub struct Program {
    pub image_decl: Option<ImageDecl>,
    pub statements: Vec<Statement>,
}

/// Image declaration: image width=800 height=600 background=#ffffff
#[derive(Debug, Clone)]
pub struct ImageDecl {
    pub width: Expr,
    pub height: Expr,
    pub background: Option<Expr>,
}

/// All possible statements
#[derive(Debug, Clone)]
pub enum Statement {
    Layer(LayerDecl),
    Effect(EffectDecl),
    Save(SaveStmt),
    Import(ImportStmt),
    FunctionDef(FunctionDef),
    Assignment(Assignment),
    Primitive(Primitive),
    ForLoop(ForLoop),
    IfStmt(IfStmt),
    FunctionCall(FunctionCall),
    Expr(Expr),
}

/// Layer declaration with optional properties
#[derive(Debug, Clone)]
pub struct LayerDecl {
    pub name: String,
    pub opacity: Option<Expr>,
    pub blend: Option<String>,
    pub mask: Option<String>,
    pub body: Vec<Statement>,
}

/// Effect declaration
#[derive(Debug, Clone)]
pub struct EffectDecl {
    pub name: String,
    pub properties: HashMap<String, Expr>,
}

/// Save statement
#[derive(Debug, Clone)]
pub struct SaveStmt {
    pub filename: Expr,
}

/// Import statement
#[derive(Debug, Clone)]
pub struct ImportStmt {
    pub path: String,
}

/// Function definition
#[derive(Debug, Clone)]
pub struct FunctionDef {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Statement>,
}

/// Function call
#[derive(Debug, Clone)]
pub struct FunctionCall {
    pub name: String,
    pub args: Vec<Expr>,
}

/// Variable assignment
#[derive(Debug, Clone)]
pub struct Assignment {
    pub name: String,
    pub value: Expr,
}

/// For loop
#[derive(Debug, Clone)]
pub struct ForLoop {
    pub var: String,
    pub start: Expr,
    pub end: Expr,
    pub body: Vec<Statement>,
}

/// If statement
#[derive(Debug, Clone)]
pub struct IfStmt {
    pub condition: Expr,
    pub then_body: Vec<Statement>,
    pub else_if: Vec<(Expr, Vec<Statement>)>,
    pub else_body: Option<Vec<Statement>>,
}

/// Drawing primitives
#[derive(Debug, Clone)]
pub enum Primitive {
    Rect(RectPrimitive),
    Circle(CirclePrimitive),
    Ellipse(EllipsePrimitive),
    Line(LinePrimitive),
    Polygon(PolygonPrimitive),
    Text(TextPrimitive),
    Image(ImagePrimitive),
}

#[derive(Debug, Clone)]
pub struct RectPrimitive {
    pub x: Expr,
    pub y: Expr,
    pub width: Expr,
    pub height: Expr,
    pub fill: Option<Expr>,
    pub stroke: Option<Expr>,
    pub stroke_width: Option<Expr>,
    pub rotation: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct CirclePrimitive {
    pub x: Expr,
    pub y: Expr,
    pub radius: Expr,
    pub fill: Option<Expr>,
    pub stroke: Option<Expr>,
    pub stroke_width: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct EllipsePrimitive {
    pub x: Expr,
    pub y: Expr,
    pub width: Expr,
    pub height: Expr,
    pub fill: Option<Expr>,
    pub stroke: Option<Expr>,
    pub stroke_width: Option<Expr>,
    pub rotation: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct LinePrimitive {
    pub x1: Expr,
    pub y1: Expr,
    pub x2: Expr,
    pub y2: Expr,
    pub stroke: Option<Expr>,
    pub stroke_width: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct PolygonPrimitive {
    pub points: Expr, // Array of (x, y) tuples
    pub fill: Option<Expr>,
    pub stroke: Option<Expr>,
    pub stroke_width: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct TextPrimitive {
    pub x: Expr,
    pub y: Expr,
    pub content: Expr,
    pub font: Option<Expr>,
    pub size: Option<Expr>,
    pub color: Option<Expr>,
    pub rotation: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct ImagePrimitive {
    pub src: Expr,
    pub x: Expr,
    pub y: Expr,
    pub width: Option<Expr>,
    pub height: Option<Expr>,
    pub rotation: Option<Expr>,
}

/// Expressions
#[derive(Debug, Clone)]
pub enum Expr {
    Number(f64),
    String(String),
    Color(String),
    Bool(bool),
    Identifier(String),
    Array(Vec<Expr>),
    Tuple(Vec<Expr>),

    // Binary operations
    BinaryOp {
        left: Box<Expr>,
        op: BinaryOperator,
        right: Box<Expr>,
    },

    // Unary operations
    UnaryOp {
        op: UnaryOperator,
        expr: Box<Expr>,
    },

    // Function/method calls
    FunctionCall {
        name: String,
        args: Vec<Expr>,
    },

    // Member access: obj.property
    MemberAccess {
        object: Box<Expr>,
        member: String,
    },

    // Method call: obj.method(args)
    MethodCall {
        object: Box<Expr>,
        method: String,
        args: Vec<Expr>,
    },

    // Gradient expressions
    LinearGradient {
        start: Box<Expr>,
        end: Box<Expr>,
        angle: Option<Box<Expr>>,
    },

    RadialGradient {
        center: Box<Expr>,
        radius: Box<Expr>,
        start: Box<Expr>,
        end: Box<Expr>,
    },

    // Pattern
    Pattern {
        src: Box<Expr>,
        repeat: Option<String>,
    },

    // Vector constructor
    Vector {
        x: Box<Expr>,
        y: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinaryOperator {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnaryOperator {
    Neg,
    Not,
}
