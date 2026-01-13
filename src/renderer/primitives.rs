//! Primitive drawing for PicScript

use super::colors::{linear_gradient_color, linear_gradient_t, parse_color};
use crate::error::Result;
use crate::interpreter::FillStyle;
use image::{Rgba, RgbaImage};
use imageproc::drawing::{
    draw_antialiased_line_segment_mut, draw_filled_circle_mut, draw_filled_rect_mut,
    draw_hollow_circle_mut, draw_hollow_rect_mut, draw_line_segment_mut, draw_polygon_mut,
};
use imageproc::point::Point;
use imageproc::rect::Rect;

/// Draw a rectangle with optional fill and stroke
pub fn draw_rect(
    img: &mut RgbaImage,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    fill: Option<&FillStyle>,
    stroke: Option<&str>,
    stroke_width: f64,
    _rotation: f64,
) -> Result<()> {
    // Fill
    if let Some(fill_style) = fill {
        match fill_style {
            FillStyle::Solid(color) => {
                let rgba = parse_color(color)?;
                let rect = Rect::at(x, y).of_size(width, height);
                draw_filled_rect_mut(img, rect, rgba);
            }
            FillStyle::LinearGradient { start, end, angle } => {
                // Draw gradient pixel by pixel
                for py in 0..height {
                    for px in 0..width {
                        let t = linear_gradient_t(
                            px as f64,
                            py as f64,
                            width as f64,
                            height as f64,
                            *angle,
                        );
                        let color = linear_gradient_color(start, end, t)?;
                        let ix = (x + px as i32) as u32;
                        let iy = (y + py as i32) as u32;
                        if ix < img.width() && iy < img.height() {
                            img.put_pixel(ix, iy, color);
                        }
                    }
                }
            }
            FillStyle::RadialGradient {
                center_x,
                center_y,
                radius,
                start,
                end,
            } => {
                let start_color = parse_color(start)?;
                let end_color = parse_color(end)?;
                for py in 0..height {
                    for px in 0..width {
                        let abs_x = x as f64 + px as f64;
                        let abs_y = y as f64 + py as f64;
                        let t = super::colors::radial_gradient_t(
                            abs_x, abs_y, *center_x, *center_y, *radius,
                        );
                        let color = super::colors::lerp_color(&start_color, &end_color, t);
                        let ix = (x + px as i32) as u32;
                        let iy = (y + py as i32) as u32;
                        if ix < img.width() && iy < img.height() {
                            img.put_pixel(ix, iy, color);
                        }
                    }
                }
            }
            FillStyle::Pattern { .. } => {
                // Pattern fill - simplified solid color for now
                let rect = Rect::at(x, y).of_size(width, height);
                draw_filled_rect_mut(img, rect, Rgba([128, 128, 128, 255]));
            }
        }
    }

    // Stroke
    if let Some(stroke_color) = stroke {
        let rgba = parse_color(stroke_color)?;
        let sw = stroke_width.max(1.0) as i32;

        // Draw stroke by drawing hollow rectangles
        for i in 0..sw {
            let rect =
                Rect::at(x - i, y - i).of_size(width + (i * 2) as u32, height + (i * 2) as u32);
            draw_hollow_rect_mut(img, rect, rgba);
        }
    }

    Ok(())
}

/// Draw a circle with optional fill and stroke
pub fn draw_circle(
    img: &mut RgbaImage,
    x: i32,
    y: i32,
    radius: i32,
    fill: Option<&FillStyle>,
    stroke: Option<&str>,
    stroke_width: f64,
) -> Result<()> {
    // Fill
    if let Some(fill_style) = fill {
        match fill_style {
            FillStyle::Solid(color) => {
                let rgba = parse_color(color)?;
                draw_filled_circle_mut(img, (x, y), radius, rgba);
            }
            FillStyle::RadialGradient {
                center_x,
                center_y,
                radius: grad_radius,
                start,
                end,
            } => {
                let start_color = parse_color(start)?;
                let end_color = parse_color(end)?;
                // Draw gradient circle pixel by pixel
                for py in -radius..=radius {
                    for px in -radius..=radius {
                        if px * px + py * py <= radius * radius {
                            let abs_x = x as f64 + px as f64;
                            let abs_y = y as f64 + py as f64;
                            let t = super::colors::radial_gradient_t(
                                abs_x,
                                abs_y,
                                *center_x,
                                *center_y,
                                *grad_radius,
                            );
                            let color = super::colors::lerp_color(&start_color, &end_color, t);
                            let ix = (x + px) as u32;
                            let iy = (y + py) as u32;
                            if ix < img.width() && iy < img.height() {
                                img.put_pixel(ix, iy, color);
                            }
                        }
                    }
                }
            }
            FillStyle::LinearGradient { start, end, angle } => {
                let diameter = radius * 2;
                for py in -radius..=radius {
                    for px in -radius..=radius {
                        if px * px + py * py <= radius * radius {
                            let t = linear_gradient_t(
                                (px + radius) as f64,
                                (py + radius) as f64,
                                diameter as f64,
                                diameter as f64,
                                *angle,
                            );
                            let color = linear_gradient_color(start, end, t)?;
                            let ix = (x + px) as u32;
                            let iy = (y + py) as u32;
                            if ix < img.width() && iy < img.height() {
                                img.put_pixel(ix, iy, color);
                            }
                        }
                    }
                }
            }
            FillStyle::Pattern { .. } => {
                draw_filled_circle_mut(img, (x, y), radius, Rgba([128, 128, 128, 255]));
            }
        }
    }

    // Stroke
    if let Some(stroke_color) = stroke {
        let rgba = parse_color(stroke_color)?;
        let sw = stroke_width.max(1.0) as i32;
        for i in 0..sw {
            draw_hollow_circle_mut(img, (x, y), radius + i, rgba);
        }
    }

    Ok(())
}

/// Draw an ellipse with optional fill and stroke
pub fn draw_ellipse(
    img: &mut RgbaImage,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    fill: Option<&FillStyle>,
    stroke: Option<&str>,
    stroke_width: f64,
    _rotation: f64,
) -> Result<()> {
    let radius_x = width / 2;
    let radius_y = height / 2;

    // Fill
    if let Some(fill_style) = fill {
        match fill_style {
            FillStyle::Solid(color) => {
                let rgba = parse_color(color)?;
                // Draw filled ellipse pixel by pixel
                for py in -radius_y..=radius_y {
                    for px in -radius_x..=radius_x {
                        let normalized_x = (px as f64 / radius_x as f64).powi(2);
                        let normalized_y = (py as f64 / radius_y as f64).powi(2);
                        if normalized_x + normalized_y <= 1.0 {
                            let ix = (x + px) as u32;
                            let iy = (y + py) as u32;
                            if ix < img.width() && iy < img.height() {
                                img.put_pixel(ix, iy, rgba);
                            }
                        }
                    }
                }
            }
            FillStyle::RadialGradient {
                center_x: grad_cx,
                center_y: grad_cy,
                radius: grad_radius,
                start,
                end,
            } => {
                let start_color = parse_color(start)?;
                let end_color = parse_color(end)?;
                for py in -radius_y..=radius_y {
                    for px in -radius_x..=radius_x {
                        let normalized_x = (px as f64 / radius_x as f64).powi(2);
                        let normalized_y = (py as f64 / radius_y as f64).powi(2);
                        if normalized_x + normalized_y <= 1.0 {
                            let abs_x = x as f64 + px as f64;
                            let abs_y = y as f64 + py as f64;
                            let t = super::colors::radial_gradient_t(
                                abs_x,
                                abs_y,
                                *grad_cx,
                                *grad_cy,
                                *grad_radius,
                            );
                            let color = super::colors::lerp_color(&start_color, &end_color, t);
                            let ix = (x + px) as u32;
                            let iy = (y + py) as u32;
                            if ix < img.width() && iy < img.height() {
                                img.put_pixel(ix, iy, color);
                            }
                        }
                    }
                }
            }
            FillStyle::LinearGradient { start, end, angle } => {
                for py in -radius_y..=radius_y {
                    for px in -radius_x..=radius_x {
                        let normalized_x = (px as f64 / radius_x as f64).powi(2);
                        let normalized_y = (py as f64 / radius_y as f64).powi(2);
                        if normalized_x + normalized_y <= 1.0 {
                            let t = linear_gradient_t(
                                (px + radius_x) as f64,
                                (py + radius_y) as f64,
                                width as f64,
                                height as f64,
                                *angle,
                            );
                            let color = linear_gradient_color(start, end, t)?;
                            let ix = (x + px) as u32;
                            let iy = (y + py) as u32;
                            if ix < img.width() && iy < img.height() {
                                img.put_pixel(ix, iy, color);
                            }
                        }
                    }
                }
            }
            FillStyle::Pattern { .. } => {
                let gray = Rgba([128, 128, 128, 255]);
                for py in -radius_y..=radius_y {
                    for px in -radius_x..=radius_x {
                        let normalized_x = (px as f64 / radius_x as f64).powi(2);
                        let normalized_y = (py as f64 / radius_y as f64).powi(2);
                        if normalized_x + normalized_y <= 1.0 {
                            let ix = (x + px) as u32;
                            let iy = (y + py) as u32;
                            if ix < img.width() && iy < img.height() {
                                img.put_pixel(ix, iy, gray);
                            }
                        }
                    }
                }
            }
        }
    }

    // Stroke
    if let Some(stroke_color) = stroke {
        let rgba = parse_color(stroke_color)?;
        let sw = stroke_width.max(1.0) as i32;

        // Draw ellipse stroke using anti-aliased approximation
        for py in -radius_y..=radius_y {
            for px in -radius_x..=radius_x {
                let normalized_x = (px as f64 / radius_x as f64).powi(2);
                let normalized_y = (py as f64 / radius_y as f64).powi(2);
                let distance_from_edge = (normalized_x + normalized_y).sqrt() - 1.0;

                // Draw stroke at the edge
                if distance_from_edge.abs()
                    < (sw as f64 / radius_x as f64).min(sw as f64 / radius_y as f64)
                {
                    let ix = (x + px) as u32;
                    let iy = (y + py) as u32;
                    if ix < img.width() && iy < img.height() {
                        img.put_pixel(ix, iy, rgba);
                    }
                }
            }
        }
    }

    Ok(())
}

/// Draw a line
pub fn draw_line(
    img: &mut RgbaImage,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    stroke: &str,
    stroke_width: f64,
) -> Result<()> {
    let rgba = parse_color(stroke)?;

    // Draw multiple parallel lines for stroke width
    let sw = stroke_width.max(1.0) as i32;
    if sw <= 1 {
        draw_antialiased_line_segment_mut(
            img,
            (x1 as i32, y1 as i32),
            (x2 as i32, y2 as i32),
            rgba,
            |a, b, t| {
                let t = t.clamp(0.0, 1.0);
                Rgba([
                    (a[0] as f32 * (1.0 - t) + b[0] as f32 * t) as u8,
                    (a[1] as f32 * (1.0 - t) + b[1] as f32 * t) as u8,
                    (a[2] as f32 * (1.0 - t) + b[2] as f32 * t) as u8,
                    (a[3] as f32 * (1.0 - t) + b[3] as f32 * t) as u8,
                ])
            },
        );
    } else {
        // For thicker lines, draw multiple parallel lines
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len = (dx * dx + dy * dy).sqrt();
        if len > 0.0 {
            let nx = -dy / len;
            let ny = dx / len;

            for i in -(sw / 2)..=(sw / 2) {
                let offset = i as f32;
                let ox = nx * offset;
                let oy = ny * offset;
                draw_line_segment_mut(
                    img,
                    ((x1 + ox) as f32, (y1 + oy) as f32),
                    ((x2 + ox) as f32, (y2 + oy) as f32),
                    rgba,
                );
            }
        }
    }

    Ok(())
}

/// Draw a polygon
pub fn draw_polygon_shape(
    img: &mut RgbaImage,
    points: &[(f64, f64)],
    fill: Option<&FillStyle>,
    stroke: Option<&str>,
    stroke_width: f64,
) -> Result<()> {
    if points.is_empty() {
        return Ok(());
    }

    let int_points: Vec<Point<i32>> = points
        .iter()
        .map(|(x, y)| Point::new(*x as i32, *y as i32))
        .collect();

    // Fill
    if let Some(fill_style) = fill {
        match fill_style {
            FillStyle::Solid(color) => {
                let rgba = parse_color(color)?;
                draw_polygon_mut(img, &int_points, rgba);
            }
            _ => {
                // For gradients, use a simple solid fill for now
                draw_polygon_mut(img, &int_points, Rgba([128, 128, 128, 255]));
            }
        }
    }

    // Stroke
    if let Some(stroke_color) = stroke {
        let rgba = parse_color(stroke_color)?;
        for i in 0..points.len() {
            let (x1, y1) = points[i];
            let (x2, y2) = points[(i + 1) % points.len()];

            let sw = stroke_width.max(1.0) as i32;
            for _ in 0..sw {
                draw_line_segment_mut(img, (x1 as f32, y1 as f32), (x2 as f32, y2 as f32), rgba);
            }
        }
    }

    Ok(())
}
