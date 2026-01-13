//! Color parsing and gradient generation for PicScript

use crate::error::{PicScriptError, Result};
use image::Rgba;

/// Named colors
pub fn named_color(name: &str) -> Option<Rgba<u8>> {
    match name.to_lowercase().as_str() {
        "red" => Some(Rgba([255, 0, 0, 255])),
        "green" => Some(Rgba([0, 128, 0, 255])),
        "blue" => Some(Rgba([0, 0, 255, 255])),
        "yellow" => Some(Rgba([255, 255, 0, 255])),
        "cyan" => Some(Rgba([0, 255, 255, 255])),
        "magenta" => Some(Rgba([255, 0, 255, 255])),
        "white" => Some(Rgba([255, 255, 255, 255])),
        "black" => Some(Rgba([0, 0, 0, 255])),
        "gray" | "grey" => Some(Rgba([128, 128, 128, 255])),
        "orange" => Some(Rgba([255, 165, 0, 255])),
        "pink" => Some(Rgba([255, 192, 203, 255])),
        "purple" => Some(Rgba([128, 0, 128, 255])),
        "brown" => Some(Rgba([139, 69, 19, 255])),
        "navy" => Some(Rgba([0, 0, 128, 255])),
        "teal" => Some(Rgba([0, 128, 128, 255])),
        "olive" => Some(Rgba([128, 128, 0, 255])),
        "maroon" => Some(Rgba([128, 0, 0, 255])),
        "lime" => Some(Rgba([0, 255, 0, 255])),
        "aqua" => Some(Rgba([0, 255, 255, 255])),
        "silver" => Some(Rgba([192, 192, 192, 255])),
        "transparent" => Some(Rgba([0, 0, 0, 0])),
        _ => None,
    }
}

/// Parse a color string to RGBA
pub fn parse_color(color: &str) -> Result<Rgba<u8>> {
    let color = color.trim();

    // Try named color first
    if let Some(rgba) = named_color(color) {
        return Ok(rgba);
    }

    // Hex color
    if color.starts_with('#') {
        return parse_hex_color(&color[1..]);
    }

    // rgb() or rgba()
    if color.starts_with("rgb(") || color.starts_with("rgba(") {
        return parse_rgb_function(color);
    }

    Err(PicScriptError::RenderError(format!(
        "Invalid color format: {}",
        color
    )))
}

fn parse_hex_color(hex: &str) -> Result<Rgba<u8>> {
    let len = hex.len();

    match len {
        3 => {
            // #RGB -> #RRGGBB
            let r = u8::from_str_radix(&hex[0..1], 16).unwrap_or(0) * 17;
            let g = u8::from_str_radix(&hex[1..2], 16).unwrap_or(0) * 17;
            let b = u8::from_str_radix(&hex[2..3], 16).unwrap_or(0) * 17;
            Ok(Rgba([r, g, b, 255]))
        }
        6 => {
            // #RRGGBB
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
            Ok(Rgba([r, g, b, 255]))
        }
        8 => {
            // #RRGGBBAA
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
            let a = u8::from_str_radix(&hex[6..8], 16).unwrap_or(255);
            Ok(Rgba([r, g, b, a]))
        }
        _ => Err(PicScriptError::RenderError(format!(
            "Invalid hex color: #{}",
            hex
        ))),
    }
}

fn parse_rgb_function(color: &str) -> Result<Rgba<u8>> {
    let is_rgba = color.starts_with("rgba");
    let inner = if is_rgba {
        color.trim_start_matches("rgba(").trim_end_matches(')')
    } else {
        color.trim_start_matches("rgb(").trim_end_matches(')')
    };

    let parts: Vec<&str> = inner.split(',').collect();

    if parts.len() < 3 {
        return Err(PicScriptError::RenderError(format!(
            "Invalid rgb/rgba format: {}",
            color
        )));
    }

    let r = parts[0].trim().parse::<u8>().unwrap_or(0);
    let g = parts[1].trim().parse::<u8>().unwrap_or(0);
    let b = parts[2].trim().parse::<u8>().unwrap_or(0);
    let a = if parts.len() > 3 {
        (parts[3].trim().parse::<f64>().unwrap_or(1.0) * 255.0) as u8
    } else {
        255
    };

    Ok(Rgba([r, g, b, a]))
}

/// Interpolate between two colors
pub fn lerp_color(start: &Rgba<u8>, end: &Rgba<u8>, t: f64) -> Rgba<u8> {
    let t = t.clamp(0.0, 1.0);
    let r = (start[0] as f64 * (1.0 - t) + end[0] as f64 * t) as u8;
    let g = (start[1] as f64 * (1.0 - t) + end[1] as f64 * t) as u8;
    let b = (start[2] as f64 * (1.0 - t) + end[2] as f64 * t) as u8;
    let a = (start[3] as f64 * (1.0 - t) + end[3] as f64 * t) as u8;
    Rgba([r, g, b, a])
}

/// Generate linear gradient color at position t (0.0 to 1.0)
pub fn linear_gradient_color(start: &str, end: &str, t: f64) -> Result<Rgba<u8>> {
    let start_color = parse_color(start)?;
    let end_color = parse_color(end)?;
    Ok(lerp_color(&start_color, &end_color, t))
}

/// Calculate linear gradient position based on pixel coordinates
pub fn linear_gradient_t(x: f64, y: f64, width: f64, height: f64, angle: f64) -> f64 {
    let angle_rad = angle.to_radians();
    let cos_a = angle_rad.cos();
    let sin_a = angle_rad.sin();

    // Normalize coordinates
    let nx = x / width;
    let ny = y / height;

    // Project onto gradient direction
    let t = nx * cos_a + ny * sin_a;
    t.clamp(0.0, 1.0)
}

/// Calculate radial gradient position
pub fn radial_gradient_t(x: f64, y: f64, center_x: f64, center_y: f64, radius: f64) -> f64 {
    let dx = x - center_x;
    let dy = y - center_y;
    let dist = (dx * dx + dy * dy).sqrt();
    (dist / radius).clamp(0.0, 1.0)
}
