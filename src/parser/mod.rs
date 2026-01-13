//! Parser module for PicScript

pub mod ast;

use crate::error::{PicScriptError, Result};
use crate::lexer::token::{Token, TokenKind};
use ast::*;
use std::collections::HashMap;

/// Parser for PicScript
pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    /// Parse the entire program
    pub fn parse(&mut self) -> Result<Program> {
        let mut image_decl = None;
        let mut statements = Vec::new();

        while !self.is_at_end() {
            self.skip_newlines();
            if self.is_at_end() {
                break;
            }

            match self.peek_kind() {
                TokenKind::Image => {
                    image_decl = Some(self.parse_image_decl()?);
                }
                _ => {
                    if let Some(stmt) = self.parse_statement()? {
                        statements.push(stmt);
                    }
                }
            }
        }

        Ok(Program {
            image_decl,
            statements,
        })
    }

    fn parse_image_decl(&mut self) -> Result<ImageDecl> {
        self.expect(TokenKind::Image)?;

        let mut width = None;
        let mut height = None;
        let mut background = None;

        // Parse properties
        while !self.check_newline() && !self.is_at_end() {
            if let TokenKind::Identifier(name) = self.peek_kind() {
                let prop_name = name.clone();
                self.advance();
                self.expect(TokenKind::Equals)?;
                let value = self.parse_expr()?;

                match prop_name.as_str() {
                    "width" => width = Some(value),
                    "height" => height = Some(value),
                    "background" => background = Some(value),
                    _ => {}
                }
            } else {
                break;
            }
        }

        Ok(ImageDecl {
            width: width.unwrap_or(Expr::Number(800.0)),
            height: height.unwrap_or(Expr::Number(600.0)),
            background,
        })
    }

    fn parse_statement(&mut self) -> Result<Option<Statement>> {
        self.skip_newlines();
        if self.is_at_end() {
            return Ok(None);
        }

        let stmt = match self.peek_kind() {
            TokenKind::Layer => Some(Statement::Layer(self.parse_layer()?)),
            TokenKind::Effect => Some(Statement::Effect(self.parse_effect()?)),
            TokenKind::Save => Some(Statement::Save(self.parse_save()?)),
            TokenKind::Import => Some(Statement::Import(self.parse_import()?)),
            TokenKind::Func => Some(Statement::FunctionDef(self.parse_function_def()?)),
            TokenKind::For => Some(Statement::ForLoop(self.parse_for_loop()?)),
            TokenKind::If => Some(Statement::IfStmt(self.parse_if_stmt()?)),
            TokenKind::Rect => Some(Statement::Primitive(self.parse_rect()?)),
            TokenKind::Circle => Some(Statement::Primitive(self.parse_circle()?)),
            TokenKind::Ellipse => Some(Statement::Primitive(self.parse_ellipse()?)),
            TokenKind::Line => Some(Statement::Primitive(self.parse_line()?)),
            TokenKind::Polygon => Some(Statement::Primitive(self.parse_polygon()?)),
            TokenKind::Text => Some(Statement::Primitive(self.parse_text()?)),
            TokenKind::Identifier(_) => {
                // Could be assignment or function call
                let expr = self.parse_expr()?;
                if self.check(TokenKind::Equals) {
                    self.advance();
                    if let Expr::Identifier(name) = expr {
                        let value = self.parse_expr()?;
                        Some(Statement::Assignment(Assignment { name, value }))
                    } else {
                        return Err(PicScriptError::ParserError(
                            "Invalid assignment target".to_string(),
                        ));
                    }
                } else if let Expr::FunctionCall { name, args } = expr {
                    Some(Statement::FunctionCall(FunctionCall { name, args }))
                } else {
                    Some(Statement::Expr(expr))
                }
            }
            TokenKind::Dedent => {
                self.advance();
                return Ok(None);
            }
            TokenKind::Newline => {
                self.advance();
                return Ok(None);
            }
            _ => {
                let token = self.peek();
                return Err(PicScriptError::ParserError(format!(
                    "Unexpected token {:?} at line {}",
                    token.kind, token.span.line
                )));
            }
        };

        Ok(stmt)
    }

    fn parse_layer(&mut self) -> Result<LayerDecl> {
        self.expect(TokenKind::Layer)?;

        // Layer name
        let name = match self.peek_kind() {
            TokenKind::String(s) => {
                let n = s.clone();
                self.advance();
                n
            }
            TokenKind::Identifier(s) => {
                let n = s.clone();
                self.advance();
                n
            }
            _ => "default".to_string(),
        };

        let mut opacity = None;
        let mut blend = None;
        let mut mask = None;

        // Parse optional properties before colon
        while !self.check(TokenKind::Colon) && !self.check_newline() && !self.is_at_end() {
            if let TokenKind::Identifier(prop) = self.peek_kind() {
                let prop_name = prop.clone();
                self.advance();
                self.expect(TokenKind::Equals)?;

                match prop_name.as_str() {
                    "opacity" => opacity = Some(self.parse_expr()?),
                    "blend" => {
                        if let TokenKind::Identifier(b) = self.peek_kind() {
                            blend = Some(b.clone());
                            self.advance();
                        }
                    }
                    "mask" => {
                        if let TokenKind::String(m) = self.peek_kind() {
                            mask = Some(m.clone());
                            self.advance();
                        }
                    }
                    _ => {}
                }
            } else {
                break;
            }
        }

        self.expect(TokenKind::Colon)?;
        self.skip_newlines();

        // Parse body (indented block)
        let body = self.parse_block()?;

        Ok(LayerDecl {
            name,
            opacity,
            blend,
            mask,
            body,
        })
    }

    fn parse_effect(&mut self) -> Result<EffectDecl> {
        self.expect(TokenKind::Effect)?;

        // Effect name
        let name = match self.peek_kind() {
            TokenKind::String(s) => {
                let n = s.clone();
                self.advance();
                n
            }
            TokenKind::Identifier(s) => {
                let n = s.clone();
                self.advance();
                n
            }
            _ => {
                return Err(PicScriptError::ParserError(
                    "Expected effect name".to_string(),
                ))
            }
        };

        let mut properties = HashMap::new();

        // Parse properties
        while !self.check_newline() && !self.is_at_end() {
            if let TokenKind::Identifier(prop) = self.peek_kind() {
                let prop_name = prop.clone();
                self.advance();
                self.expect(TokenKind::Equals)?;
                let value = self.parse_expr()?;
                properties.insert(prop_name, value);
            } else {
                break;
            }
        }

        Ok(EffectDecl { name, properties })
    }

    fn parse_save(&mut self) -> Result<SaveStmt> {
        self.expect(TokenKind::Save)?;
        let filename = self.parse_expr()?;
        Ok(SaveStmt { filename })
    }

    fn parse_import(&mut self) -> Result<ImportStmt> {
        self.expect(TokenKind::Import)?;
        let path = match self.peek_kind() {
            TokenKind::String(s) => {
                let p = s.clone();
                self.advance();
                p
            }
            _ => {
                return Err(PicScriptError::ParserError(
                    "Expected import path string".to_string(),
                ))
            }
        };
        Ok(ImportStmt { path })
    }

    fn parse_function_def(&mut self) -> Result<FunctionDef> {
        self.expect(TokenKind::Func)?;

        let name = match self.peek_kind() {
            TokenKind::Identifier(n) => {
                let fn_name = n.clone();
                self.advance();
                fn_name
            }
            _ => {
                return Err(PicScriptError::ParserError(
                    "Expected function name".to_string(),
                ))
            }
        };

        self.expect(TokenKind::LeftParen)?;

        let mut params = Vec::new();
        while !self.check(TokenKind::RightParen) {
            if let TokenKind::Identifier(p) = self.peek_kind() {
                params.push(p.clone());
                self.advance();
                if self.check(TokenKind::Comma) {
                    self.advance();
                }
            } else {
                break;
            }
        }

        self.expect(TokenKind::RightParen)?;
        self.expect(TokenKind::Colon)?;
        self.skip_newlines();

        let body = self.parse_block()?;

        Ok(FunctionDef { name, params, body })
    }

    fn parse_for_loop(&mut self) -> Result<ForLoop> {
        self.expect(TokenKind::For)?;

        let var = match self.peek_kind() {
            TokenKind::Identifier(v) => {
                let var_name = v.clone();
                self.advance();
                var_name
            }
            _ => {
                return Err(PicScriptError::ParserError(
                    "Expected loop variable".to_string(),
                ))
            }
        };

        self.expect(TokenKind::In)?;

        let start = self.parse_primary()?;
        self.expect(TokenKind::DotDot)?;
        let end = self.parse_primary()?;

        self.expect(TokenKind::Colon)?;
        self.skip_newlines();

        let body = self.parse_block()?;

        Ok(ForLoop {
            var,
            start,
            end,
            body,
        })
    }

    fn parse_if_stmt(&mut self) -> Result<IfStmt> {
        self.expect(TokenKind::If)?;

        let condition = self.parse_expr()?;
        self.expect(TokenKind::Colon)?;
        self.skip_newlines();

        let then_body = self.parse_block()?;

        let mut else_if = Vec::new();
        let mut else_body = None;

        // Check for else if and else
        while self.check(TokenKind::Else) {
            self.advance();
            if self.check(TokenKind::If) {
                self.advance();
                let cond = self.parse_expr()?;
                self.expect(TokenKind::Colon)?;
                self.skip_newlines();
                let body = self.parse_block()?;
                else_if.push((cond, body));
            } else {
                self.expect(TokenKind::Colon)?;
                self.skip_newlines();
                else_body = Some(self.parse_block()?);
                break;
            }
        }

        Ok(IfStmt {
            condition,
            then_body,
            else_if,
            else_body,
        })
    }

    fn parse_block(&mut self) -> Result<Vec<Statement>> {
        let mut statements = Vec::new();

        if !self.check(TokenKind::Indent) {
            return Ok(statements);
        }
        self.advance(); // consume INDENT

        while !self.check(TokenKind::Dedent) && !self.is_at_end() {
            self.skip_newlines();
            if self.check(TokenKind::Dedent) || self.is_at_end() {
                break;
            }
            if let Some(stmt) = self.parse_statement()? {
                statements.push(stmt);
            }
        }

        if self.check(TokenKind::Dedent) {
            self.advance();
        }

        Ok(statements)
    }

    fn parse_rect(&mut self) -> Result<Primitive> {
        self.expect(TokenKind::Rect)?;
        let props = self.parse_properties()?;

        Ok(Primitive::Rect(RectPrimitive {
            x: props.get("x").cloned().unwrap_or(Expr::Number(0.0)),
            y: props.get("y").cloned().unwrap_or(Expr::Number(0.0)),
            width: props.get("width").cloned().unwrap_or(Expr::Number(100.0)),
            height: props.get("height").cloned().unwrap_or(Expr::Number(100.0)),
            fill: props.get("fill").cloned(),
            stroke: props.get("stroke").cloned(),
            stroke_width: props.get("stroke-width").cloned(),
            rotation: props.get("rotation").cloned(),
        }))
    }

    fn parse_circle(&mut self) -> Result<Primitive> {
        self.expect(TokenKind::Circle)?;
        let props = self.parse_properties()?;

        Ok(Primitive::Circle(CirclePrimitive {
            x: props.get("x").cloned().unwrap_or(Expr::Number(0.0)),
            y: props.get("y").cloned().unwrap_or(Expr::Number(0.0)),
            radius: props.get("radius").cloned().unwrap_or(Expr::Number(50.0)),
            fill: props.get("fill").cloned(),
            stroke: props.get("stroke").cloned(),
            stroke_width: props.get("stroke-width").cloned(),
        }))
    }

    fn parse_ellipse(&mut self) -> Result<Primitive> {
        self.expect(TokenKind::Ellipse)?;
        let props = self.parse_properties()?;

        Ok(Primitive::Ellipse(EllipsePrimitive {
            x: props.get("x").cloned().unwrap_or(Expr::Number(0.0)),
            y: props.get("y").cloned().unwrap_or(Expr::Number(0.0)),
            width: props.get("width").cloned().unwrap_or(Expr::Number(100.0)),
            height: props.get("height").cloned().unwrap_or(Expr::Number(100.0)),
            fill: props.get("fill").cloned(),
            stroke: props.get("stroke").cloned(),
            stroke_width: props.get("stroke-width").cloned(),
            rotation: props.get("rotation").cloned(),
        }))
    }

    fn parse_line(&mut self) -> Result<Primitive> {
        self.expect(TokenKind::Line)?;
        let props = self.parse_properties()?;

        Ok(Primitive::Line(LinePrimitive {
            x1: props.get("x1").cloned().unwrap_or(Expr::Number(0.0)),
            y1: props.get("y1").cloned().unwrap_or(Expr::Number(0.0)),
            x2: props.get("x2").cloned().unwrap_or(Expr::Number(100.0)),
            y2: props.get("y2").cloned().unwrap_or(Expr::Number(100.0)),
            stroke: props.get("stroke").cloned(),
            stroke_width: props.get("stroke-width").cloned(),
        }))
    }

    fn parse_polygon(&mut self) -> Result<Primitive> {
        self.expect(TokenKind::Polygon)?;
        let props = self.parse_properties()?;

        Ok(Primitive::Polygon(PolygonPrimitive {
            points: props.get("points").cloned().unwrap_or(Expr::Array(vec![])),
            fill: props.get("fill").cloned(),
            stroke: props.get("stroke").cloned(),
            stroke_width: props.get("stroke-width").cloned(),
        }))
    }

    fn parse_text(&mut self) -> Result<Primitive> {
        self.expect(TokenKind::Text)?;
        let props = self.parse_properties()?;

        Ok(Primitive::Text(TextPrimitive {
            x: props.get("x").cloned().unwrap_or(Expr::Number(0.0)),
            y: props.get("y").cloned().unwrap_or(Expr::Number(0.0)),
            content: props
                .get("content")
                .cloned()
                .unwrap_or(Expr::String(String::new())),
            font: props.get("font").cloned(),
            size: props.get("size").cloned(),
            color: props.get("color").cloned(),
            rotation: props.get("rotation").cloned(),
        }))
    }

    fn parse_properties(&mut self) -> Result<HashMap<String, Expr>> {
        let mut props = HashMap::new();

        while !self.check_newline() && !self.is_at_end() && !self.check(TokenKind::Dedent) {
            if let TokenKind::Identifier(name) = self.peek_kind() {
                let prop_name = name.clone();
                self.advance();
                self.expect(TokenKind::Equals)?;
                let value = self.parse_expr()?;
                props.insert(prop_name, value);
            } else {
                break;
            }
        }

        Ok(props)
    }

    fn parse_expr(&mut self) -> Result<Expr> {
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Result<Expr> {
        let mut left = self.parse_term()?;

        while matches!(
            self.peek_kind(),
            TokenKind::DoubleEquals
                | TokenKind::NotEquals
                | TokenKind::LessThan
                | TokenKind::GreaterThan
                | TokenKind::LessEquals
                | TokenKind::GreaterEquals
        ) {
            let op = match self.peek_kind() {
                TokenKind::DoubleEquals => BinaryOperator::Eq,
                TokenKind::NotEquals => BinaryOperator::Ne,
                TokenKind::LessThan => BinaryOperator::Lt,
                TokenKind::GreaterThan => BinaryOperator::Gt,
                TokenKind::LessEquals => BinaryOperator::Le,
                TokenKind::GreaterEquals => BinaryOperator::Ge,
                _ => unreachable!(),
            };
            self.advance();
            let right = self.parse_term()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr> {
        let mut left = self.parse_factor()?;

        while matches!(self.peek_kind(), TokenKind::Plus | TokenKind::Minus) {
            let op = match self.peek_kind() {
                TokenKind::Plus => BinaryOperator::Add,
                TokenKind::Minus => BinaryOperator::Sub,
                _ => unreachable!(),
            };
            self.advance();
            let right = self.parse_factor()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<Expr> {
        let mut left = self.parse_power()?;

        while matches!(
            self.peek_kind(),
            TokenKind::Star | TokenKind::Slash | TokenKind::Percent
        ) {
            let op = match self.peek_kind() {
                TokenKind::Star => BinaryOperator::Mul,
                TokenKind::Slash => BinaryOperator::Div,
                TokenKind::Percent => BinaryOperator::Mod,
                _ => unreachable!(),
            };
            self.advance();
            let right = self.parse_power()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_power(&mut self) -> Result<Expr> {
        let left = self.parse_unary()?;

        if self.check(TokenKind::DoubleStar) {
            self.advance();
            let right = self.parse_power()?; // Right associative
            return Ok(Expr::BinaryOp {
                left: Box::new(left),
                op: BinaryOperator::Pow,
                right: Box::new(right),
            });
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr> {
        if self.check(TokenKind::Minus) {
            self.advance();
            let expr = self.parse_unary()?;
            return Ok(Expr::UnaryOp {
                op: UnaryOperator::Neg,
                expr: Box::new(expr),
            });
        }

        self.parse_call()
    }

    fn parse_call(&mut self) -> Result<Expr> {
        let mut expr = self.parse_primary()?;

        loop {
            if self.check(TokenKind::LeftParen) {
                self.advance();
                let args = self.parse_args()?;
                self.expect(TokenKind::RightParen)?;

                if let Expr::Identifier(name) = expr {
                    expr = Expr::FunctionCall { name, args };
                } else if let Expr::MemberAccess { object, member } = expr {
                    expr = Expr::MethodCall {
                        object,
                        method: member,
                        args,
                    };
                }
            } else if self.check(TokenKind::Dot) {
                self.advance();
                if let TokenKind::Identifier(member) = self.peek_kind() {
                    let member_name = member.clone();
                    self.advance();
                    expr = Expr::MemberAccess {
                        object: Box::new(expr),
                        member: member_name,
                    };
                }
            } else {
                break;
            }
        }

        Ok(expr)
    }

    fn parse_args(&mut self) -> Result<Vec<Expr>> {
        let mut args = Vec::new();

        if !self.check(TokenKind::RightParen) {
            args.push(self.parse_expr()?);
            while self.check(TokenKind::Comma) {
                self.advance();
                if !self.check(TokenKind::RightParen) {
                    args.push(self.parse_expr()?);
                }
            }
        }

        Ok(args)
    }

    fn parse_primary(&mut self) -> Result<Expr> {
        match self.peek_kind() {
            TokenKind::Number(n) => {
                let val = n;
                self.advance();
                Ok(Expr::Number(val))
            }
            TokenKind::String(s) => {
                let val = s.clone();
                self.advance();
                Ok(Expr::String(val))
            }
            TokenKind::Color(c) => {
                let val = c.clone();
                self.advance();
                Ok(Expr::Color(val))
            }
            TokenKind::Identifier(name) => {
                let id = name.clone();
                self.advance();

                // Check for special function calls like linear-gradient, radial-gradient, etc.
                match id.as_str() {
                    "linear-gradient" => self.parse_linear_gradient(),
                    "radial-gradient" => self.parse_radial_gradient(),
                    "pattern" => self.parse_pattern(),
                    "Vector" => self.parse_vector_constructor(),
                    "rgb" | "rgba" => self.parse_rgb_function(&id),
                    _ => Ok(Expr::Identifier(id)),
                }
            }
            TokenKind::LeftParen => {
                self.advance();
                let expr = self.parse_expr()?;

                // Check if this is a tuple
                if self.check(TokenKind::Comma) {
                    let mut items = vec![expr];
                    while self.check(TokenKind::Comma) {
                        self.advance();
                        if !self.check(TokenKind::RightParen) {
                            items.push(self.parse_expr()?);
                        }
                    }
                    self.expect(TokenKind::RightParen)?;
                    return Ok(Expr::Tuple(items));
                }

                self.expect(TokenKind::RightParen)?;
                Ok(expr)
            }
            TokenKind::LeftBracket => {
                self.advance();
                let mut items = Vec::new();

                if !self.check(TokenKind::RightBracket) {
                    items.push(self.parse_expr()?);
                    while self.check(TokenKind::Comma) {
                        self.advance();
                        if !self.check(TokenKind::RightBracket) {
                            items.push(self.parse_expr()?);
                        }
                    }
                }

                self.expect(TokenKind::RightBracket)?;
                Ok(Expr::Array(items))
            }
            _ => {
                let token = self.peek();
                Err(PicScriptError::ParserError(format!(
                    "Unexpected token {:?} at line {}",
                    token.kind, token.span.line
                )))
            }
        }
    }

    fn parse_linear_gradient(&mut self) -> Result<Expr> {
        self.expect(TokenKind::LeftParen)?;

        let mut start = None;
        let mut end = None;
        let mut angle = None;

        while !self.check(TokenKind::RightParen) {
            if let TokenKind::Identifier(prop) = self.peek_kind() {
                let prop_name = prop.clone();
                self.advance();
                self.expect(TokenKind::Equals)?;
                let value = self.parse_expr()?;

                match prop_name.as_str() {
                    "start" => start = Some(value),
                    "end" => end = Some(value),
                    "angle" => angle = Some(value),
                    _ => {}
                }

                if self.check(TokenKind::Comma) {
                    self.advance();
                }
            } else {
                break;
            }
        }

        self.expect(TokenKind::RightParen)?;

        Ok(Expr::LinearGradient {
            start: Box::new(start.unwrap_or(Expr::Color("#000000".to_string()))),
            end: Box::new(end.unwrap_or(Expr::Color("#ffffff".to_string()))),
            angle: angle.map(Box::new),
        })
    }

    fn parse_radial_gradient(&mut self) -> Result<Expr> {
        self.expect(TokenKind::LeftParen)?;

        let mut center = None;
        let mut radius = None;
        let mut start = None;
        let mut end = None;

        while !self.check(TokenKind::RightParen) {
            if let TokenKind::Identifier(prop) = self.peek_kind() {
                let prop_name = prop.clone();
                self.advance();
                self.expect(TokenKind::Equals)?;
                let value = self.parse_expr()?;

                match prop_name.as_str() {
                    "center" => center = Some(value),
                    "radius" => radius = Some(value),
                    "start" => start = Some(value),
                    "end" => end = Some(value),
                    _ => {}
                }

                if self.check(TokenKind::Comma) {
                    self.advance();
                }
            } else {
                break;
            }
        }

        self.expect(TokenKind::RightParen)?;

        Ok(Expr::RadialGradient {
            center: Box::new(
                center.unwrap_or(Expr::Tuple(vec![Expr::Number(0.0), Expr::Number(0.0)])),
            ),
            radius: Box::new(radius.unwrap_or(Expr::Number(100.0))),
            start: Box::new(start.unwrap_or(Expr::Color("#000000".to_string()))),
            end: Box::new(end.unwrap_or(Expr::Color("#ffffff".to_string()))),
        })
    }

    fn parse_pattern(&mut self) -> Result<Expr> {
        self.expect(TokenKind::LeftParen)?;

        let mut src = None;
        let mut repeat = None;

        while !self.check(TokenKind::RightParen) {
            if let TokenKind::Identifier(prop) = self.peek_kind() {
                let prop_name = prop.clone();
                self.advance();
                self.expect(TokenKind::Equals)?;

                match prop_name.as_str() {
                    "src" => {
                        if let TokenKind::String(s) = self.peek_kind() {
                            src = Some(Expr::String(s.clone()));
                            self.advance();
                        }
                    }
                    "repeat" => {
                        if let TokenKind::String(r) = self.peek_kind() {
                            repeat = Some(r.clone());
                            self.advance();
                        }
                    }
                    _ => {
                        self.parse_expr()?;
                    }
                }

                if self.check(TokenKind::Comma) {
                    self.advance();
                }
            } else {
                break;
            }
        }

        self.expect(TokenKind::RightParen)?;

        Ok(Expr::Pattern {
            src: Box::new(src.unwrap_or(Expr::String(String::new()))),
            repeat,
        })
    }

    fn parse_vector_constructor(&mut self) -> Result<Expr> {
        self.expect(TokenKind::LeftParen)?;
        let x = self.parse_expr()?;
        self.expect(TokenKind::Comma)?;
        let y = self.parse_expr()?;
        self.expect(TokenKind::RightParen)?;

        Ok(Expr::Vector {
            x: Box::new(x),
            y: Box::new(y),
        })
    }

    fn parse_rgb_function(&mut self, func_name: &str) -> Result<Expr> {
        self.expect(TokenKind::LeftParen)?;
        let mut args = Vec::new();

        if !self.check(TokenKind::RightParen) {
            args.push(self.parse_expr()?);
            while self.check(TokenKind::Comma) {
                self.advance();
                args.push(self.parse_expr()?);
            }
        }

        self.expect(TokenKind::RightParen)?;

        Ok(Expr::FunctionCall {
            name: func_name.to_string(),
            args,
        })
    }

    // Helper methods
    fn is_at_end(&self) -> bool {
        self.pos >= self.tokens.len() || matches!(self.peek_kind(), TokenKind::Eof)
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn peek_kind(&self) -> TokenKind {
        self.tokens
            .get(self.pos)
            .map(|t| t.kind.clone())
            .unwrap_or(TokenKind::Eof)
    }

    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.pos += 1;
        }
        &self.tokens[self.pos - 1]
    }

    fn check(&self, kind: TokenKind) -> bool {
        std::mem::discriminant(&self.peek_kind()) == std::mem::discriminant(&kind)
    }

    fn check_newline(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Newline | TokenKind::Eof)
    }

    fn expect(&mut self, kind: TokenKind) -> Result<&Token> {
        if self.check(kind.clone()) {
            Ok(self.advance())
        } else {
            Err(PicScriptError::ParserError(format!(
                "Expected {:?} but found {:?} at line {}",
                kind,
                self.peek_kind(),
                self.peek().span.line
            )))
        }
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek_kind(), TokenKind::Newline) {
            self.advance();
        }
    }
}
