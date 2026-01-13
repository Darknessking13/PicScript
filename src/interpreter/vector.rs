//! Vector math library for PicScript

use super::scope::Value;

/// 2D Vector operations
#[derive(Debug, Clone, Copy)]
pub struct Vector2D {
    pub x: f64,
    pub y: f64,
}

impl Vector2D {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::Vector { x, y } => Some(Self { x: *x, y: *y }),
            Value::Tuple(items) if items.len() == 2 => {
                let x = items[0].to_number();
                let y = items[1].to_number();
                Some(Self { x, y })
            }
            _ => None,
        }
    }

    pub fn add(&self, other: &Vector2D) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    pub fn sub(&self, other: &Vector2D) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }

    pub fn scale(&self, factor: f64) -> Self {
        Self {
            x: self.x * factor,
            y: self.y * factor,
        }
    }

    pub fn rotate(&self, angle_degrees: f64) -> Self {
        let angle_rad = angle_degrees.to_radians();
        let cos_a = angle_rad.cos();
        let sin_a = angle_rad.sin();
        Self {
            x: self.x * cos_a - self.y * sin_a,
            y: self.x * sin_a + self.y * cos_a,
        }
    }

    pub fn length(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn normalize(&self) -> Self {
        let len = self.length();
        if len == 0.0 {
            Self { x: 0.0, y: 0.0 }
        } else {
            Self {
                x: self.x / len,
                y: self.y / len,
            }
        }
    }

    pub fn dot(&self, other: &Vector2D) -> f64 {
        self.x * other.x + self.y * other.y
    }

    pub fn to_value(&self) -> Value {
        Value::Vector {
            x: self.x,
            y: self.y,
        }
    }
}

/// Call a vector method
pub fn call_vector_method(vec: &Vector2D, method: &str, args: &[Value]) -> Option<Value> {
    match method {
        "add" => {
            let other = args.get(0).and_then(Vector2D::from_value)?;
            Some(vec.add(&other).to_value())
        }
        "sub" => {
            let other = args.get(0).and_then(Vector2D::from_value)?;
            Some(vec.sub(&other).to_value())
        }
        "scale" => {
            let factor = args.get(0).map(|v| v.to_number())?;
            Some(vec.scale(factor).to_value())
        }
        "rotate" => {
            let angle = args.get(0).map(|v| v.to_number())?;
            Some(vec.rotate(angle).to_value())
        }
        "length" => Some(Value::Number(vec.length())),
        "normalize" => Some(vec.normalize().to_value()),
        "dot" => {
            let other = args.get(0).and_then(Vector2D::from_value)?;
            Some(Value::Number(vec.dot(&other)))
        }
        "x" => Some(Value::Number(vec.x)),
        "y" => Some(Value::Number(vec.y)),
        _ => None,
    }
}

/// Get vector property
pub fn get_vector_property(vec: &Vector2D, property: &str) -> Option<Value> {
    match property {
        "x" => Some(Value::Number(vec.x)),
        "y" => Some(Value::Number(vec.y)),
        _ => None,
    }
}
