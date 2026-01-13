//! Variable scoping for PicScript interpreter

use std::collections::HashMap;

/// A scope for storing variables
#[derive(Debug, Clone)]
pub struct Scope {
    variables: HashMap<String, Value>,
    parent: Option<Box<Scope>>,
}

/// Runtime values
#[derive(Debug, Clone)]
pub enum Value {
    Number(f64),
    String(String),
    Color(String),
    Bool(bool),
    Array(Vec<Value>),
    Tuple(Vec<Value>),
    Vector { x: f64, y: f64 },
    Gradient(GradientValue),
    Pattern(PatternValue),
    Null,
}

#[derive(Debug, Clone)]
pub enum GradientValue {
    Linear {
        start: String,
        end: String,
        angle: f64,
    },
    Radial {
        center_x: f64,
        center_y: f64,
        radius: f64,
        start: String,
        end: String,
    },
}

#[derive(Debug, Clone)]
pub struct PatternValue {
    pub src: String,
    pub repeat: String,
}

impl Value {
    pub fn to_number(&self) -> f64 {
        match self {
            Value::Number(n) => *n,
            Value::Bool(b) => {
                if *b {
                    1.0
                } else {
                    0.0
                }
            }
            _ => 0.0,
        }
    }

    pub fn to_string_val(&self) -> String {
        match self {
            Value::String(s) => s.clone(),
            Value::Color(c) => c.clone(),
            Value::Number(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            _ => String::new(),
        }
    }

    pub fn to_bool(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Number(n) => *n != 0.0,
            Value::String(s) => !s.is_empty(),
            Value::Null => false,
            _ => true,
        }
    }

    pub fn to_color(&self) -> String {
        match self {
            Value::Color(c) => c.clone(),
            Value::String(s) => s.clone(),
            _ => "#000000".to_string(),
        }
    }
}

impl Scope {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
            parent: None,
        }
    }

    pub fn with_parent(parent: Scope) -> Self {
        Self {
            variables: HashMap::new(),
            parent: Some(Box::new(parent)),
        }
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        self.variables
            .get(name)
            .or_else(|| self.parent.as_ref().and_then(|p| p.get(name)))
    }

    pub fn set(&mut self, name: String, value: Value) {
        self.variables.insert(name, value);
    }

    pub fn update(&mut self, name: &str, value: Value) -> bool {
        if self.variables.contains_key(name) {
            self.variables.insert(name.to_string(), value);
            true
        } else if let Some(parent) = &mut self.parent {
            parent.update(name, value)
        } else {
            false
        }
    }
}

impl Default for Scope {
    fn default() -> Self {
        Self::new()
    }
}

impl Scope {
    /// Take ownership of the parent scope
    pub fn take_parent(self) -> Option<Box<Scope>> {
        self.parent
    }
}
