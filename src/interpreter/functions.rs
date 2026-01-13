//! Built-in and user-defined functions for PicScript

use super::scope::Value;
use crate::parser::ast::Statement;
use rand::Rng;

/// User-defined function
#[derive(Debug, Clone)]
pub struct UserFunction {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Statement>,
}

/// Built-in functions
pub fn call_builtin(name: &str, args: &[Value]) -> Option<Value> {
    match name {
        "rand" => {
            let min = args.get(0).map(|v| v.to_number()).unwrap_or(0.0);
            let max = args.get(1).map(|v| v.to_number()).unwrap_or(1.0);
            let value = rand::thread_rng().gen_range(min..=max);
            Some(Value::Number(value))
        }
        "abs" => {
            let n = args.get(0).map(|v| v.to_number()).unwrap_or(0.0);
            Some(Value::Number(n.abs()))
        }
        "sin" => {
            let n = args.get(0).map(|v| v.to_number()).unwrap_or(0.0);
            Some(Value::Number(n.to_radians().sin()))
        }
        "cos" => {
            let n = args.get(0).map(|v| v.to_number()).unwrap_or(0.0);
            Some(Value::Number(n.to_radians().cos()))
        }
        "tan" => {
            let n = args.get(0).map(|v| v.to_number()).unwrap_or(0.0);
            Some(Value::Number(n.to_radians().tan()))
        }
        "sqrt" => {
            let n = args.get(0).map(|v| v.to_number()).unwrap_or(0.0);
            Some(Value::Number(n.sqrt()))
        }
        "floor" => {
            let n = args.get(0).map(|v| v.to_number()).unwrap_or(0.0);
            Some(Value::Number(n.floor()))
        }
        "ceil" => {
            let n = args.get(0).map(|v| v.to_number()).unwrap_or(0.0);
            Some(Value::Number(n.ceil()))
        }
        "round" => {
            let n = args.get(0).map(|v| v.to_number()).unwrap_or(0.0);
            Some(Value::Number(n.round()))
        }
        "min" => {
            let a = args.get(0).map(|v| v.to_number()).unwrap_or(0.0);
            let b = args.get(1).map(|v| v.to_number()).unwrap_or(0.0);
            Some(Value::Number(a.min(b)))
        }
        "max" => {
            let a = args.get(0).map(|v| v.to_number()).unwrap_or(0.0);
            let b = args.get(1).map(|v| v.to_number()).unwrap_or(0.0);
            Some(Value::Number(a.max(b)))
        }
        "rgb" => {
            let r = args.get(0).map(|v| v.to_number() as u8).unwrap_or(0);
            let g = args.get(1).map(|v| v.to_number() as u8).unwrap_or(0);
            let b = args.get(2).map(|v| v.to_number() as u8).unwrap_or(0);
            Some(Value::Color(format!("#{:02x}{:02x}{:02x}", r, g, b)))
        }
        "rgba" => {
            let r = args.get(0).map(|v| v.to_number() as u8).unwrap_or(0);
            let g = args.get(1).map(|v| v.to_number() as u8).unwrap_or(0);
            let b = args.get(2).map(|v| v.to_number() as u8).unwrap_or(0);
            let a = args
                .get(3)
                .map(|v| (v.to_number() * 255.0) as u8)
                .unwrap_or(255);
            Some(Value::Color(format!(
                "#{:02x}{:02x}{:02x}{:02x}",
                r, g, b, a
            )))
        }
        _ => None,
    }
}
