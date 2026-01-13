//! Main interpreter module for PicScript

pub mod functions;
pub mod scope;
pub mod vector;

use crate::error::{PicScriptError, Result};
use crate::parser::ast::*;
use functions::{call_builtin, UserFunction};
use scope::{GradientValue, PatternValue, Scope, Value};
use std::collections::HashMap;
use std::path::Path;
use vector::{call_vector_method, get_vector_property, Vector2D};

/// Rendering command produced by interpreter
#[derive(Debug, Clone)]
pub enum RenderCommand {
    SetCanvas {
        width: u32,
        height: u32,
        background: Option<String>,
    },
    BeginLayer {
        name: String,
        opacity: f64,
        blend: String,
        mask: Option<String>,
    },
    EndLayer,
    DrawRect {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        fill: Option<FillStyle>,
        stroke: Option<String>,
        stroke_width: f64,
        rotation: f64,
    },
    DrawCircle {
        x: f64,
        y: f64,
        radius: f64,
        fill: Option<FillStyle>,
        stroke: Option<String>,
        stroke_width: f64,
    },
    DrawEllipse {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        fill: Option<FillStyle>,
        stroke: Option<String>,
        stroke_width: f64,
        rotation: f64,
    },
    DrawLine {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        stroke: String,
        stroke_width: f64,
    },
    DrawPolygon {
        points: Vec<(f64, f64)>,
        fill: Option<FillStyle>,
        stroke: Option<String>,
        stroke_width: f64,
    },
    DrawText {
        x: f64,
        y: f64,
        content: String,
        font: String,
        size: f64,
        color: String,
        rotation: f64,
    },
    DrawImage {
        src: String,
        x: f64,
        y: f64,
        width: Option<f64>,
        height: Option<f64>,
        rotation: f64,
    },
    ApplyEffect {
        name: String,
        properties: HashMap<String, f64>,
    },
    Save {
        filename: String,
    },
}

/// Fill style for shapes
#[derive(Debug, Clone)]
pub enum FillStyle {
    Solid(String),
    LinearGradient {
        start: String,
        end: String,
        angle: f64,
    },
    RadialGradient {
        center_x: f64,
        center_y: f64,
        radius: f64,
        start: String,
        end: String,
    },
    Pattern {
        src: String,
        repeat: String,
    },
}

/// Interpreter for PicScript
pub struct Interpreter {
    scope: Scope,
    functions: HashMap<String, UserFunction>,
    commands: Vec<RenderCommand>,
    base_path: Option<String>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            scope: Scope::new(),
            functions: HashMap::new(),
            commands: Vec::new(),
            base_path: None,
        }
    }

    pub fn with_base_path(mut self, path: &str) -> Self {
        self.base_path = Some(path.to_string());
        self
    }

    /// Evaluate a program and return render commands
    pub fn evaluate(&mut self, program: &Program) -> Result<Vec<RenderCommand>> {
        // Handle image declaration
        if let Some(image_decl) = &program.image_decl {
            let width = self.eval_expr(&image_decl.width)?.to_number() as u32;
            let height = self.eval_expr(&image_decl.height)?.to_number() as u32;
            let background = image_decl
                .background
                .as_ref()
                .map(|bg| self.eval_expr(bg))
                .transpose()?
                .map(|v| v.to_color());

            self.commands.push(RenderCommand::SetCanvas {
                width,
                height,
                background,
            });
        }

        // Process statements
        for stmt in &program.statements {
            self.eval_statement(stmt)?;
        }

        Ok(std::mem::take(&mut self.commands))
    }

    fn eval_statement(&mut self, stmt: &Statement) -> Result<()> {
        match stmt {
            Statement::Layer(layer) => self.eval_layer(layer)?,
            Statement::Effect(effect) => self.eval_effect(effect)?,
            Statement::Save(save) => self.eval_save(save)?,
            Statement::Import(import) => self.eval_import(import)?,
            Statement::FunctionDef(func_def) => {
                self.functions.insert(
                    func_def.name.clone(),
                    UserFunction {
                        name: func_def.name.clone(),
                        params: func_def.params.clone(),
                        body: func_def.body.clone(),
                    },
                );
            }
            Statement::Assignment(assign) => {
                let value = self.eval_expr(&assign.value)?;
                self.scope.set(assign.name.clone(), value);
            }
            Statement::Primitive(prim) => self.eval_primitive(prim)?,
            Statement::ForLoop(for_loop) => self.eval_for_loop(for_loop)?,
            Statement::IfStmt(if_stmt) => self.eval_if_stmt(if_stmt)?,
            Statement::FunctionCall(call) => {
                self.call_function(&call.name, &call.args)?;
            }
            Statement::Expr(expr) => {
                self.eval_expr(expr)?;
            }
        }
        Ok(())
    }

    fn eval_layer(&mut self, layer: &LayerDecl) -> Result<()> {
        let opacity = layer
            .opacity
            .as_ref()
            .map(|e| self.eval_expr(e))
            .transpose()?
            .map(|v| v.to_number())
            .unwrap_or(1.0);

        let blend = layer.blend.clone().unwrap_or_else(|| "normal".to_string());
        let mask = layer.mask.clone();

        self.commands.push(RenderCommand::BeginLayer {
            name: layer.name.clone(),
            opacity,
            blend,
            mask,
        });

        // Create new scope for layer
        let old_scope = std::mem::replace(&mut self.scope, Scope::new());
        self.scope = Scope::with_parent(old_scope);

        for stmt in &layer.body {
            self.eval_statement(stmt)?;
        }

        // Restore scope
        if let Some(parent) = std::mem::take(&mut self.scope).take_parent() {
            self.scope = *parent;
        }

        self.commands.push(RenderCommand::EndLayer);
        Ok(())
    }

    fn eval_effect(&mut self, effect: &EffectDecl) -> Result<()> {
        let mut properties = HashMap::new();
        for (key, expr) in &effect.properties {
            let value = self.eval_expr(expr)?.to_number();
            properties.insert(key.clone(), value);
        }

        self.commands.push(RenderCommand::ApplyEffect {
            name: effect.name.clone(),
            properties,
        });
        Ok(())
    }

    fn eval_save(&mut self, save: &SaveStmt) -> Result<()> {
        let filename = self.eval_expr(&save.filename)?.to_string_val();
        self.commands.push(RenderCommand::Save { filename });
        Ok(())
    }

    fn eval_import(&mut self, import: &ImportStmt) -> Result<()> {
        let import_path = if let Some(base) = &self.base_path {
            Path::new(base)
                .parent()
                .map(|p| p.join(&import.path))
                .unwrap_or_else(|| Path::new(&import.path).to_path_buf())
        } else {
            Path::new(&import.path).to_path_buf()
        };

        let source =
            std::fs::read_to_string(&import_path).map_err(|e| PicScriptError::IoError(e))?;

        // Parse and evaluate imported file
        let mut lexer = crate::lexer::Lexer::new(&source);
        let tokens = lexer.tokenize()?;
        let mut parser = crate::parser::Parser::new(tokens);
        let program = parser.parse()?;

        // Only import function definitions and top-level assignments
        for stmt in &program.statements {
            match stmt {
                Statement::FunctionDef(func_def) => {
                    self.functions.insert(
                        func_def.name.clone(),
                        UserFunction {
                            name: func_def.name.clone(),
                            params: func_def.params.clone(),
                            body: func_def.body.clone(),
                        },
                    );
                }
                Statement::Assignment(assign) => {
                    let value = self.eval_expr(&assign.value)?;
                    self.scope.set(assign.name.clone(), value);
                }
                _ => {}
            }
        }

        Ok(())
    }

    fn eval_primitive(&mut self, prim: &Primitive) -> Result<()> {
        match prim {
            Primitive::Rect(rect) => {
                let x = self.eval_expr(&rect.x)?.to_number();
                let y = self.eval_expr(&rect.y)?.to_number();
                let width = self.eval_expr(&rect.width)?.to_number();
                let height = self.eval_expr(&rect.height)?.to_number();
                let fill = rect.fill.as_ref().map(|e| self.eval_fill(e)).transpose()?;
                let stroke = rect
                    .stroke
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_color());
                let stroke_width = rect
                    .stroke_width
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_number())
                    .unwrap_or(1.0);
                let rotation = rect
                    .rotation
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_number())
                    .unwrap_or(0.0);

                self.commands.push(RenderCommand::DrawRect {
                    x,
                    y,
                    width,
                    height,
                    fill,
                    stroke,
                    stroke_width,
                    rotation,
                });
            }
            Primitive::Circle(circle) => {
                let x = self.eval_expr(&circle.x)?.to_number();
                let y = self.eval_expr(&circle.y)?.to_number();
                let radius = self.eval_expr(&circle.radius)?.to_number();
                let fill = circle
                    .fill
                    .as_ref()
                    .map(|e| self.eval_fill(e))
                    .transpose()?;
                let stroke = circle
                    .stroke
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_color());
                let stroke_width = circle
                    .stroke_width
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_number())
                    .unwrap_or(1.0);

                self.commands.push(RenderCommand::DrawCircle {
                    x,
                    y,
                    radius,
                    fill,
                    stroke,
                    stroke_width,
                });
            }
            Primitive::Ellipse(ellipse) => {
                let x = self.eval_expr(&ellipse.x)?.to_number();
                let y = self.eval_expr(&ellipse.y)?.to_number();
                let width = self.eval_expr(&ellipse.width)?.to_number();
                let height = self.eval_expr(&ellipse.height)?.to_number();
                let fill = ellipse
                    .fill
                    .as_ref()
                    .map(|e| self.eval_fill(e))
                    .transpose()?;
                let stroke = ellipse
                    .stroke
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_color());
                let stroke_width = ellipse
                    .stroke_width
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_number())
                    .unwrap_or(1.0);
                let rotation = ellipse
                    .rotation
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_number())
                    .unwrap_or(0.0);

                self.commands.push(RenderCommand::DrawEllipse {
                    x,
                    y,
                    width,
                    height,
                    fill,
                    stroke,
                    stroke_width,
                    rotation,
                });
            }
            Primitive::Line(line) => {
                let x1 = self.eval_expr(&line.x1)?.to_number();
                let y1 = self.eval_expr(&line.y1)?.to_number();
                let x2 = self.eval_expr(&line.x2)?.to_number();
                let y2 = self.eval_expr(&line.y2)?.to_number();
                let stroke = line
                    .stroke
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_color())
                    .unwrap_or_else(|| "#000000".to_string());
                let stroke_width = line
                    .stroke_width
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_number())
                    .unwrap_or(1.0);

                self.commands.push(RenderCommand::DrawLine {
                    x1,
                    y1,
                    x2,
                    y2,
                    stroke,
                    stroke_width,
                });
            }
            Primitive::Polygon(polygon) => {
                let points_val = self.eval_expr(&polygon.points)?;
                let points = self.extract_points(&points_val)?;
                let fill = polygon
                    .fill
                    .as_ref()
                    .map(|e| self.eval_fill(e))
                    .transpose()?;
                let stroke = polygon
                    .stroke
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_color());
                let stroke_width = polygon
                    .stroke_width
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_number())
                    .unwrap_or(1.0);

                self.commands.push(RenderCommand::DrawPolygon {
                    points,
                    fill,
                    stroke,
                    stroke_width,
                });
            }
            Primitive::Text(text) => {
                let x = self.eval_expr(&text.x)?.to_number();
                let y = self.eval_expr(&text.y)?.to_number();
                let content = self.eval_expr(&text.content)?.to_string_val();
                let font = text
                    .font
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_string_val())
                    .unwrap_or_else(|| "sans-serif".to_string());
                let size = text
                    .size
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_number())
                    .unwrap_or(16.0);
                let color = text
                    .color
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_color())
                    .unwrap_or_else(|| "#000000".to_string());
                let rotation = text
                    .rotation
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_number())
                    .unwrap_or(0.0);

                self.commands.push(RenderCommand::DrawText {
                    x,
                    y,
                    content,
                    font,
                    size,
                    color,
                    rotation,
                });
            }
            Primitive::Image(img) => {
                let src = self.eval_expr(&img.src)?.to_string_val();
                let x = self.eval_expr(&img.x)?.to_number();
                let y = self.eval_expr(&img.y)?.to_number();
                let width = img
                    .width
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_number());
                let height = img
                    .height
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_number());
                let rotation = img
                    .rotation
                    .as_ref()
                    .map(|e| self.eval_expr(e))
                    .transpose()?
                    .map(|v| v.to_number())
                    .unwrap_or(0.0);

                self.commands.push(RenderCommand::DrawImage {
                    src,
                    x,
                    y,
                    width,
                    height,
                    rotation,
                });
            }
        }
        Ok(())
    }

    fn eval_for_loop(&mut self, for_loop: &ForLoop) -> Result<()> {
        let start = self.eval_expr(&for_loop.start)?.to_number() as i64;
        let end = self.eval_expr(&for_loop.end)?.to_number() as i64;

        for i in start..end {
            self.scope
                .set(for_loop.var.clone(), Value::Number(i as f64));
            for stmt in &for_loop.body {
                self.eval_statement(stmt)?;
            }
        }

        Ok(())
    }

    fn eval_if_stmt(&mut self, if_stmt: &IfStmt) -> Result<()> {
        let condition = self.eval_expr(&if_stmt.condition)?.to_bool();

        if condition {
            for stmt in &if_stmt.then_body {
                self.eval_statement(stmt)?;
            }
        } else {
            // Check else if clauses
            let mut executed = false;
            for (cond, body) in &if_stmt.else_if {
                if self.eval_expr(cond)?.to_bool() {
                    for stmt in body {
                        self.eval_statement(stmt)?;
                    }
                    executed = true;
                    break;
                }
            }

            // Execute else block if no else if matched
            if !executed {
                if let Some(else_body) = &if_stmt.else_body {
                    for stmt in else_body {
                        self.eval_statement(stmt)?;
                    }
                }
            }
        }

        Ok(())
    }

    fn call_function(&mut self, name: &str, args: &[Expr]) -> Result<Value> {
        // Evaluate arguments
        let mut arg_values = Vec::new();
        for arg in args {
            arg_values.push(self.eval_expr(arg)?);
        }

        // Check built-in functions first
        if let Some(result) = call_builtin(name, &arg_values) {
            return Ok(result);
        }

        // Check user functions
        if let Some(func) = self.functions.get(name).cloned() {
            let old_scope = std::mem::replace(&mut self.scope, Scope::new());
            self.scope = Scope::with_parent(old_scope);

            // Bind parameters
            for (param, value) in func.params.iter().zip(arg_values.into_iter()) {
                self.scope.set(param.clone(), value);
            }

            // Execute body
            for stmt in &func.body {
                self.eval_statement(stmt)?;
            }

            // Restore scope
            if let Some(parent) = std::mem::take(&mut self.scope).take_parent() {
                self.scope = *parent;
            }

            return Ok(Value::Null);
        }

        Err(PicScriptError::RuntimeError(format!(
            "Unknown function: {}",
            name
        )))
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value> {
        match expr {
            Expr::Number(n) => Ok(Value::Number(*n)),
            Expr::String(s) => Ok(Value::String(s.clone())),
            Expr::Color(c) => Ok(Value::Color(c.clone())),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Identifier(name) => self.scope.get(name).cloned().ok_or_else(|| {
                PicScriptError::RuntimeError(format!("Undefined variable: {}", name))
            }),
            Expr::Array(items) => {
                let mut values = Vec::new();
                for item in items {
                    values.push(self.eval_expr(item)?);
                }
                Ok(Value::Array(values))
            }
            Expr::Tuple(items) => {
                let mut values = Vec::new();
                for item in items {
                    values.push(self.eval_expr(item)?);
                }
                Ok(Value::Tuple(values))
            }
            Expr::BinaryOp { left, op, right } => {
                let left_val = self.eval_expr(left)?;
                let right_val = self.eval_expr(right)?;
                self.eval_binary_op(&left_val, *op, &right_val)
            }
            Expr::UnaryOp { op, expr } => {
                let val = self.eval_expr(expr)?;
                match op {
                    UnaryOperator::Neg => Ok(Value::Number(-val.to_number())),
                    UnaryOperator::Not => Ok(Value::Bool(!val.to_bool())),
                }
            }
            Expr::FunctionCall { name, args } => self.call_function(name, args),
            Expr::MemberAccess { object, member } => {
                let obj = self.eval_expr(object)?;
                match &obj {
                    Value::Vector { x, y } => {
                        let vec = Vector2D::new(*x, *y);
                        get_vector_property(&vec, member).ok_or_else(|| {
                            PicScriptError::RuntimeError(format!(
                                "Unknown vector property: {}",
                                member
                            ))
                        })
                    }
                    _ => Err(PicScriptError::RuntimeError(format!(
                        "Cannot access member '{}' on non-object",
                        member
                    ))),
                }
            }
            Expr::MethodCall {
                object,
                method,
                args,
            } => {
                let obj = self.eval_expr(object)?;
                let mut arg_values = Vec::new();
                for arg in args {
                    arg_values.push(self.eval_expr(arg)?);
                }

                match &obj {
                    Value::Vector { x, y } => {
                        let vec = Vector2D::new(*x, *y);
                        call_vector_method(&vec, method, &arg_values).ok_or_else(|| {
                            PicScriptError::RuntimeError(format!(
                                "Unknown vector method: {}",
                                method
                            ))
                        })
                    }
                    _ => Err(PicScriptError::RuntimeError(format!(
                        "Cannot call method '{}' on non-object",
                        method
                    ))),
                }
            }
            Expr::LinearGradient { start, end, angle } => {
                let start_color = self.eval_expr(start)?.to_color();
                let end_color = self.eval_expr(end)?.to_color();
                let angle_val = angle
                    .as_ref()
                    .map(|a| self.eval_expr(a))
                    .transpose()?
                    .map(|v| v.to_number())
                    .unwrap_or(0.0);

                Ok(Value::Gradient(GradientValue::Linear {
                    start: start_color,
                    end: end_color,
                    angle: angle_val,
                }))
            }
            Expr::RadialGradient {
                center,
                radius,
                start,
                end,
            } => {
                let center_val = self.eval_expr(center)?;
                let (cx, cy) = match center_val {
                    Value::Tuple(items) if items.len() == 2 => {
                        (items[0].to_number(), items[1].to_number())
                    }
                    _ => (0.0, 0.0),
                };
                let radius_val = self.eval_expr(radius)?.to_number();
                let start_color = self.eval_expr(start)?.to_color();
                let end_color = self.eval_expr(end)?.to_color();

                Ok(Value::Gradient(GradientValue::Radial {
                    center_x: cx,
                    center_y: cy,
                    radius: radius_val,
                    start: start_color,
                    end: end_color,
                }))
            }
            Expr::Pattern { src, repeat } => {
                let src_val = self.eval_expr(src)?.to_string_val();
                Ok(Value::Pattern(PatternValue {
                    src: src_val,
                    repeat: repeat.clone().unwrap_or_else(|| "repeat".to_string()),
                }))
            }
            Expr::Vector { x, y } => {
                let x_val = self.eval_expr(x)?.to_number();
                let y_val = self.eval_expr(y)?.to_number();
                Ok(Value::Vector { x: x_val, y: y_val })
            }
        }
    }

    fn eval_binary_op(&self, left: &Value, op: BinaryOperator, right: &Value) -> Result<Value> {
        match op {
            BinaryOperator::Add => Ok(Value::Number(left.to_number() + right.to_number())),
            BinaryOperator::Sub => Ok(Value::Number(left.to_number() - right.to_number())),
            BinaryOperator::Mul => Ok(Value::Number(left.to_number() * right.to_number())),
            BinaryOperator::Div => {
                let r = right.to_number();
                if r == 0.0 {
                    Err(PicScriptError::RuntimeError("Division by zero".to_string()))
                } else {
                    Ok(Value::Number(left.to_number() / r))
                }
            }
            BinaryOperator::Mod => Ok(Value::Number(left.to_number() % right.to_number())),
            BinaryOperator::Pow => Ok(Value::Number(left.to_number().powf(right.to_number()))),
            BinaryOperator::Eq => Ok(Value::Bool(left.to_number() == right.to_number())),
            BinaryOperator::Ne => Ok(Value::Bool(left.to_number() != right.to_number())),
            BinaryOperator::Lt => Ok(Value::Bool(left.to_number() < right.to_number())),
            BinaryOperator::Gt => Ok(Value::Bool(left.to_number() > right.to_number())),
            BinaryOperator::Le => Ok(Value::Bool(left.to_number() <= right.to_number())),
            BinaryOperator::Ge => Ok(Value::Bool(left.to_number() >= right.to_number())),
        }
    }

    fn eval_fill(&mut self, expr: &Expr) -> Result<FillStyle> {
        let value = self.eval_expr(expr)?;
        match value {
            Value::Color(c) => Ok(FillStyle::Solid(c)),
            Value::Gradient(GradientValue::Linear { start, end, angle }) => {
                Ok(FillStyle::LinearGradient { start, end, angle })
            }
            Value::Gradient(GradientValue::Radial {
                center_x,
                center_y,
                radius,
                start,
                end,
            }) => Ok(FillStyle::RadialGradient {
                center_x,
                center_y,
                radius,
                start,
                end,
            }),
            Value::Pattern(PatternValue { src, repeat }) => Ok(FillStyle::Pattern { src, repeat }),
            _ => Ok(FillStyle::Solid(value.to_color())),
        }
    }

    fn extract_points(&self, value: &Value) -> Result<Vec<(f64, f64)>> {
        match value {
            Value::Array(items) => {
                let mut points = Vec::new();
                for item in items {
                    match item {
                        Value::Tuple(coords) if coords.len() == 2 => {
                            points.push((coords[0].to_number(), coords[1].to_number()));
                        }
                        Value::Array(coords) if coords.len() == 2 => {
                            points.push((coords[0].to_number(), coords[1].to_number()));
                        }
                        _ => {}
                    }
                }
                Ok(points)
            }
            _ => Ok(Vec::new()),
        }
    }
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}
