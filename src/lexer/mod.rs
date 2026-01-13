//! Lexer module for PicScript

pub mod token;

use crate::error::{PicScriptError, Result};
use token::{Span, Token, TokenKind};

/// Lexer for tokenizing PicScript source code
pub struct Lexer {
    source: Vec<char>,
    pos: usize,
    line: usize,
    column: usize,
    indent_stack: Vec<usize>,
    pending_tokens: Vec<Token>,
    at_line_start: bool,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.chars().collect(),
            pos: 0,
            line: 1,
            column: 1,
            indent_stack: vec![0],
            pending_tokens: Vec::new(),
            at_line_start: true,
        }
    }

    /// Tokenize the entire source
    pub fn tokenize(&mut self) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();

        while !self.is_at_end() {
            // Drain any pending tokens first
            while let Some(token) = self.pending_tokens.pop() {
                tokens.push(token);
            }

            if let Some(token) = self.next_token()? {
                tokens.push(token);
            }
        }

        // Add remaining dedents
        while self.indent_stack.len() > 1 {
            self.indent_stack.pop();
            tokens.push(Token::new(
                TokenKind::Dedent,
                self.current_span(),
                String::new(),
            ));
        }

        tokens.push(Token::new(
            TokenKind::Eof,
            self.current_span(),
            String::new(),
        ));
        Ok(tokens)
    }

    fn next_token(&mut self) -> Result<Option<Token>> {
        // Handle indentation at line start
        if self.at_line_start {
            self.at_line_start = false;
            if let Some(token) = self.handle_indentation()? {
                return Ok(Some(token));
            }
        }

        self.skip_whitespace();

        if self.is_at_end() {
            return Ok(None);
        }

        let start = self.pos;
        let start_line = self.line;
        let start_col = self.column;
        let c = self.advance();

        let kind = match c {
            // Comments
            '#' if self.peek() != Some('#') && !self.is_color_start() => {
                // Actually check if it's a color
                self.pos = start;
                self.column = start_col;
                if self.peek_color() {
                    return self.scan_color(start, start_line, start_col);
                }
                self.advance(); // skip #
                while !self.is_at_end() && self.peek() != Some('\n') {
                    self.advance();
                }
                return self.next_token();
            }

            // Newlines
            '\n' => {
                self.line += 1;
                self.column = 1;
                self.at_line_start = true;
                TokenKind::Newline
            }

            // Skip carriage return
            '\r' => return self.next_token(),

            // Single-character tokens
            '(' => TokenKind::LeftParen,
            ')' => TokenKind::RightParen,
            '[' => TokenKind::LeftBracket,
            ']' => TokenKind::RightBracket,
            '{' => TokenKind::LeftBrace,
            '}' => TokenKind::RightBrace,
            ',' => TokenKind::Comma,
            ':' => TokenKind::Colon,
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '%' => TokenKind::Percent,

            // Multi-character tokens
            '*' => {
                if self.match_char('*') {
                    TokenKind::DoubleStar
                } else {
                    TokenKind::Star
                }
            }
            '/' => TokenKind::Slash,
            '=' => {
                if self.match_char('=') {
                    TokenKind::DoubleEquals
                } else {
                    TokenKind::Equals
                }
            }
            '!' => {
                if self.match_char('=') {
                    TokenKind::NotEquals
                } else {
                    return Err(PicScriptError::LexerError(format!(
                        "Unexpected character '!' at line {}, column {}",
                        start_line, start_col
                    )));
                }
            }
            '<' => {
                if self.match_char('=') {
                    TokenKind::LessEquals
                } else {
                    TokenKind::LessThan
                }
            }
            '>' => {
                if self.match_char('=') {
                    TokenKind::GreaterEquals
                } else {
                    TokenKind::GreaterThan
                }
            }
            '.' => {
                if self.match_char('.') {
                    TokenKind::DotDot
                } else {
                    TokenKind::Dot
                }
            }

            // Strings
            '"' => return self.scan_string(start, start_line, start_col),

            // Colors
            '#' => {
                self.pos = start;
                self.column = start_col;
                return self.scan_color(start, start_line, start_col);
            }

            // Numbers
            c if c.is_ascii_digit() => {
                self.pos = start;
                self.column = start_col;
                return self.scan_number(start, start_line, start_col, false);
            }

            // Identifiers and keywords
            c if c.is_alphabetic() || c == '_' => {
                self.pos = start;
                self.column = start_col;
                return self.scan_identifier(start, start_line, start_col);
            }

            _ => {
                return Err(PicScriptError::LexerError(format!(
                    "Unexpected character '{}' at line {}, column {}",
                    c, start_line, start_col
                )));
            }
        };

        let lexeme: String = self.source[start..self.pos].iter().collect();
        Ok(Some(Token::new(
            kind,
            Span::new(start, self.pos, start_line, start_col),
            lexeme,
        )))
    }

    fn handle_indentation(&mut self) -> Result<Option<Token>> {
        let mut spaces = 0;
        while self.peek() == Some(' ') || self.peek() == Some('\t') {
            if self.advance() == '\t' {
                spaces += 4; // Tab = 4 spaces
            } else {
                spaces += 1;
            }
        }

        // Skip blank lines and comment-only lines
        if self.peek() == Some('\n') || self.peek() == Some('#') {
            return Ok(None);
        }

        let current_indent = *self.indent_stack.last().unwrap_or(&0);

        if spaces > current_indent {
            self.indent_stack.push(spaces);
            return Ok(Some(Token::new(
                TokenKind::Indent,
                self.current_span(),
                String::new(),
            )));
        } else if spaces < current_indent {
            while self.indent_stack.len() > 1 && *self.indent_stack.last().unwrap() > spaces {
                self.indent_stack.pop();
                self.pending_tokens.push(Token::new(
                    TokenKind::Dedent,
                    self.current_span(),
                    String::new(),
                ));
            }
            if let Some(token) = self.pending_tokens.pop() {
                return Ok(Some(token));
            }
        }

        Ok(None)
    }

    fn scan_string(
        &mut self,
        start: usize,
        start_line: usize,
        start_col: usize,
    ) -> Result<Option<Token>> {
        let mut value = String::new();

        while !self.is_at_end() && self.peek() != Some('"') {
            if self.peek() == Some('\n') {
                self.line += 1;
                self.column = 1;
            }
            if self.peek() == Some('\\') {
                self.advance();
                match self.peek() {
                    Some('n') => {
                        self.advance();
                        value.push('\n');
                    }
                    Some('t') => {
                        self.advance();
                        value.push('\t');
                    }
                    Some('\\') => {
                        self.advance();
                        value.push('\\');
                    }
                    Some('"') => {
                        self.advance();
                        value.push('"');
                    }
                    _ => value.push('\\'),
                }
            } else {
                value.push(self.advance());
            }
        }

        if self.is_at_end() {
            return Err(PicScriptError::LexerError(format!(
                "Unterminated string at line {}, column {}",
                start_line, start_col
            )));
        }

        self.advance(); // closing "

        Ok(Some(Token::new(
            TokenKind::String(value.clone()),
            Span::new(start, self.pos, start_line, start_col),
            value,
        )))
    }

    fn is_color_start(&self) -> bool {
        // Check if following characters are hex digits
        let mut i = self.pos;
        let mut count = 0;
        while i < self.source.len() && self.source[i].is_ascii_hexdigit() {
            count += 1;
            i += 1;
            if count >= 3 {
                return true;
            }
        }
        false
    }

    fn peek_color(&self) -> bool {
        if self.peek() != Some('#') {
            return false;
        }
        let mut i = self.pos + 1;
        let mut count = 0;
        while i < self.source.len() && self.source[i].is_ascii_hexdigit() {
            count += 1;
            i += 1;
        }
        count == 3 || count == 6 || count == 8
    }

    fn scan_color(
        &mut self,
        start: usize,
        start_line: usize,
        start_col: usize,
    ) -> Result<Option<Token>> {
        self.advance(); // skip #
        let color_start = self.pos;

        while !self.is_at_end() && self.peek().map(|c| c.is_ascii_hexdigit()).unwrap_or(false) {
            self.advance();
        }

        let color: String = self.source[color_start..self.pos].iter().collect();
        let full_color = format!("#{}", color);

        if color.len() != 3 && color.len() != 6 && color.len() != 8 {
            return Err(PicScriptError::LexerError(format!(
                "Invalid color '{}' at line {}, column {}. Expected 3, 6, or 8 hex digits.",
                full_color, start_line, start_col
            )));
        }

        Ok(Some(Token::new(
            TokenKind::Color(full_color.clone()),
            Span::new(start, self.pos, start_line, start_col),
            full_color,
        )))
    }

    fn scan_number(
        &mut self,
        start: usize,
        start_line: usize,
        start_col: usize,
        negative: bool,
    ) -> Result<Option<Token>> {
        if negative {
            self.advance(); // skip -
        }

        while !self.is_at_end() && self.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
            self.advance();
        }

        // Decimal part
        if self.peek() == Some('.')
            && self
                .peek_next()
                .map(|c| c.is_ascii_digit())
                .unwrap_or(false)
        {
            self.advance(); // skip .
            while !self.is_at_end() && self.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                self.advance();
            }
        }

        let lexeme: String = self.source[start..self.pos].iter().collect();
        let value: f64 = lexeme.parse().map_err(|_| {
            PicScriptError::LexerError(format!(
                "Invalid number '{}' at line {}, column {}",
                lexeme, start_line, start_col
            ))
        })?;

        Ok(Some(Token::new(
            TokenKind::Number(value),
            Span::new(start, self.pos, start_line, start_col),
            lexeme,
        )))
    }

    fn scan_identifier(
        &mut self,
        start: usize,
        start_line: usize,
        start_col: usize,
    ) -> Result<Option<Token>> {
        while !self.is_at_end() {
            let c = self.peek().unwrap();

            if c.is_alphanumeric() || c == '_' {
                self.advance();
            } else if c == '-' {
                // Only allow hyphen if followed by a letter or underscore
                // This distinguishes kebab-case-identifiers from subtraction (x-y or x-10)
                if let Some(next) = self.peek_next() {
                    if next.is_alphabetic() || next == '_' {
                        self.advance(); // consume '-'
                        continue;
                    }
                }
                break; // '-' is an operator
            } else {
                break;
            }
        }

        let lexeme: String = self.source[start..self.pos].iter().collect();

        let kind = match lexeme.as_str() {
            "image" => TokenKind::Image,
            "layer" => TokenKind::Layer,
            "effect" => TokenKind::Effect,
            "save" => TokenKind::Save,
            "for" => TokenKind::For,
            "in" => TokenKind::In,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "func" => TokenKind::Func,
            "import" => TokenKind::Import,
            "rect" => TokenKind::Rect,
            "circle" => TokenKind::Circle,
            "ellipse" => TokenKind::Ellipse,
            "line" => TokenKind::Line,
            "polygon" => TokenKind::Polygon,
            "text" => TokenKind::Text,
            _ => TokenKind::Identifier(lexeme.clone()),
        };

        Ok(Some(Token::new(
            kind,
            Span::new(start, self.pos, start_line, start_col),
            lexeme,
        )))
    }

    fn skip_whitespace(&mut self) {
        while !self.is_at_end() {
            match self.peek() {
                Some(' ') | Some('\t') | Some('\r') => {
                    self.advance();
                }
                _ => break,
            }
        }
    }

    fn is_at_end(&self) -> bool {
        self.pos >= self.source.len()
    }

    fn peek(&self) -> Option<char> {
        self.source.get(self.pos).copied()
    }

    fn peek_next(&self) -> Option<char> {
        self.source.get(self.pos + 1).copied()
    }

    fn advance(&mut self) -> char {
        let c = self.source[self.pos];
        self.pos += 1;
        self.column += 1;
        c
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn current_span(&self) -> Span {
        Span::new(self.pos, self.pos, self.line, self.column)
    }
}
