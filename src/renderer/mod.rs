//! Main renderer module for PicScript

pub mod colors;
pub mod effects;
pub mod layers;
pub mod primitives;
pub mod text;

use crate::error::{PicScriptError, Result};
use crate::interpreter::RenderCommand;
use effects::process_effect;
use image::{DynamicImage, GenericImageView, Rgba, RgbaImage};
use layers::{composite_layer, BlendMode, Layer};
use std::collections::HashMap;
use std::path::Path;

/// Main renderer for PicScript
pub struct Renderer {
    canvas: RgbaImage,
    width: u32,
    height: u32,
    layers: Vec<Layer>,
    current_layer: Option<usize>,
    masks: HashMap<String, RgbaImage>,
    base_path: Option<String>,
}

impl Renderer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            canvas: RgbaImage::new(width, height),
            width,
            height,
            layers: Vec::new(),
            current_layer: None,
            masks: HashMap::new(),
            base_path: None,
        }
    }

    pub fn with_base_path(mut self, path: &str) -> Self {
        self.base_path = Some(path.to_string());
        self
    }

    /// Process render commands and produce final image
    pub fn render(&mut self, commands: &[RenderCommand]) -> Result<()> {
        for command in commands {
            self.process_command(command)?;
        }

        // Composite all layers onto canvas
        self.composite_layers();

        Ok(())
    }

    fn process_command(&mut self, command: &RenderCommand) -> Result<()> {
        match command {
            RenderCommand::SetCanvas {
                width,
                height,
                background,
            } => {
                self.width = *width;
                self.height = *height;
                self.canvas = RgbaImage::new(*width, *height);

                // Fill background
                if let Some(bg) = background {
                    let color = colors::parse_color(bg)?;
                    for pixel in self.canvas.pixels_mut() {
                        *pixel = color;
                    }
                }
            }

            RenderCommand::BeginLayer {
                name,
                opacity,
                blend,
                mask,
            } => {
                let mut layer = Layer::new(name.clone(), self.width, self.height)
                    .with_opacity(*opacity)
                    .with_blend_mode(BlendMode::from_str(blend));

                if let Some(mask_name) = mask {
                    layer = layer.with_mask(mask_name.clone());
                }

                self.layers.push(layer);
                self.current_layer = Some(self.layers.len() - 1);
            }

            RenderCommand::EndLayer => {
                self.current_layer = None;
            }

            RenderCommand::DrawRect {
                x,
                y,
                width,
                height,
                fill,
                stroke,
                stroke_width,
                rotation,
            } => {
                let target = self.get_target_surface();
                primitives::draw_rect(
                    target,
                    *x as i32,
                    *y as i32,
                    *width as u32,
                    *height as u32,
                    fill.as_ref(),
                    stroke.as_deref(),
                    *stroke_width,
                    *rotation,
                )?;
            }

            RenderCommand::DrawCircle {
                x,
                y,
                radius,
                fill,
                stroke,
                stroke_width,
            } => {
                let target = self.get_target_surface();
                primitives::draw_circle(
                    target,
                    *x as i32,
                    *y as i32,
                    *radius as i32,
                    fill.as_ref(),
                    stroke.as_deref(),
                    *stroke_width,
                )?;
            }

            RenderCommand::DrawEllipse {
                x,
                y,
                width,
                height,
                fill,
                stroke,
                stroke_width,
                rotation,
            } => {
                let target = self.get_target_surface();
                primitives::draw_ellipse(
                    target,
                    *x as i32,
                    *y as i32,
                    *width as i32,
                    *height as i32,
                    fill.as_ref(),
                    stroke.as_deref(),
                    *stroke_width,
                    *rotation,
                )?;
            }

            RenderCommand::DrawLine {
                x1,
                y1,
                x2,
                y2,
                stroke,
                stroke_width,
            } => {
                let target = self.get_target_surface();
                primitives::draw_line(
                    target,
                    *x1 as f32,
                    *y1 as f32,
                    *x2 as f32,
                    *y2 as f32,
                    stroke,
                    *stroke_width,
                )?;
            }

            RenderCommand::DrawPolygon {
                points,
                fill,
                stroke,
                stroke_width,
            } => {
                let target = self.get_target_surface();
                primitives::draw_polygon_shape(
                    target,
                    points,
                    fill.as_ref(),
                    stroke.as_deref(),
                    *stroke_width,
                )?;
            }

            RenderCommand::DrawText {
                x,
                y,
                content,
                font,
                size,
                color,
                rotation,
            } => {
                let target = self.get_target_surface();
                text::draw_text_on_image(target, *x, *y, content, font, *size, color, *rotation)?;
            }

            RenderCommand::DrawImage {
                src,
                x,
                y,
                width,
                height,
                rotation,
            } => {
                self.draw_embedded_image(src, *x, *y, *width, *height, *rotation)?;
            }

            RenderCommand::ApplyEffect { name, properties } => {
                let target = self.get_target_surface();
                process_effect(target, name, properties);
            }

            RenderCommand::Save { filename } => {
                let img = self.snapshot();
                self.save_image(&img, filename)?;
            }
        }

        Ok(())
    }

    /// Create a snapshot of the current state (canvas + layers)
    fn snapshot(&self) -> RgbaImage {
        let mut img = self.canvas.clone();
        for layer in &self.layers {
            layers::composite_layer(&mut img, layer, &self.masks);
        }
        img
    }

    fn get_target_surface(&mut self) -> &mut RgbaImage {
        if let Some(idx) = self.current_layer {
            &mut self.layers[idx].image
        } else {
            &mut self.canvas
        }
    }

    fn composite_layers(&mut self) {
        for layer in &self.layers {
            composite_layer(&mut self.canvas, layer, &self.masks);
        }
    }

    fn draw_embedded_image(
        &mut self,
        src: &str,
        x: f64,
        y: f64,
        width: Option<f64>,
        height: Option<f64>,
        _rotation: f64,
    ) -> Result<()> {
        let img_path = if let Some(base) = &self.base_path {
            Path::new(base)
                .parent()
                .map(|p| p.join(src))
                .unwrap_or_else(|| Path::new(src).to_path_buf())
        } else {
            Path::new(src).to_path_buf()
        };

        let img = image::open(&img_path).map_err(|e| {
            PicScriptError::RenderError(format!("Failed to load image {}: {}", src, e))
        })?;

        let (src_width, src_height) = img.dimensions();
        let target_width = width.map(|w| w as u32).unwrap_or(src_width);
        let target_height = height.map(|h| h as u32).unwrap_or(src_height);

        // Resize if needed
        let resized = if target_width != src_width || target_height != src_height {
            img.resize_exact(
                target_width,
                target_height,
                image::imageops::FilterType::Lanczos3,
            )
        } else {
            img
        };

        // Blit onto target surface
        let target = self.get_target_surface();
        let rgba = resized.to_rgba8();

        for py in 0..target_height.min(target.height() - y as u32) {
            for px in 0..target_width.min(target.width() - x as u32) {
                let src_pixel = rgba.get_pixel(px, py);
                if src_pixel[3] > 0 {
                    let dx = (x as u32 + px) as u32;
                    let dy = (y as u32 + py) as u32;
                    if dx < target.width() && dy < target.height() {
                        let dst = target.get_pixel(dx, dy);
                        let alpha = src_pixel[3] as f64 / 255.0;
                        target.put_pixel(
                            dx,
                            dy,
                            Rgba([
                                (src_pixel[0] as f64 * alpha + dst[0] as f64 * (1.0 - alpha)) as u8,
                                (src_pixel[1] as f64 * alpha + dst[1] as f64 * (1.0 - alpha)) as u8,
                                (src_pixel[2] as f64 * alpha + dst[2] as f64 * (1.0 - alpha)) as u8,
                                src_pixel[3].max(dst[3]),
                            ]),
                        );
                    }
                }
            }
        }

        Ok(())
    }

    fn save_image(&self, img: &RgbaImage, filename: &str) -> Result<()> {
        let output_path = if let Some(base) = &self.base_path {
            Path::new(base)
                .parent()
                .map(|p| p.join(filename))
                .unwrap_or_else(|| Path::new(filename).to_path_buf())
        } else {
            Path::new(filename).to_path_buf()
        };

        // Determine format from extension
        let ext = output_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png")
            .to_lowercase();

        match ext.as_str() {
            "png" => {
                img.save(&output_path)?;
            }
            "jpg" | "jpeg" => {
                let dynamic = DynamicImage::ImageRgba8(img.clone());
                dynamic.to_rgb8().save(&output_path)?;
            }
            "svg" => {
                self.save_svg(img, &output_path)?;
            }
            _ => {
                img.save(&output_path)?;
            }
        }

        println!("Saved output to: {}", output_path.display());
        Ok(())
    }

    fn save_svg(&self, img: &RgbaImage, path: &Path) -> Result<()> {
        use std::io::Write;

        let mut svg = String::new();
        svg.push_str(&format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 {} {}">
"#,
            self.width, self.height, self.width, self.height
        ));

        // Convert raster to embedded PNG for SVG export
        // This is a simplified export that just embeds the raster image
        svg.push_str("  <!-- PicScript SVG Export -->\n");
        svg.push_str(&format!(
            "  <rect width=\"{}\" height=\"{}\" fill=\"#ffffff\"/>\n",
            self.width, self.height
        ));

        // Embed the raster as base64
        let mut png_bytes = Vec::new();
        {
            use std::io::Cursor;
            img.write_to(&mut Cursor::new(&mut png_bytes), image::ImageFormat::Png)?;
        }
        let base64 = base64_encode(&png_bytes);
        svg.push_str(&format!(
            "  <image href=\"data:image/png;base64,{}\" width=\"{}\" height=\"{}\"/>\n",
            base64, self.width, self.height
        ));

        svg.push_str("</svg>\n");

        let mut file = std::fs::File::create(path)?;
        file.write_all(svg.as_bytes())?;

        Ok(())
    }

    /// Get the final canvas
    pub fn get_canvas(&self) -> &RgbaImage {
        &self.canvas
    }
}

/// Simple base64 encoder
fn base64_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let mut result = String::new();
    let mut chunks = data.chunks(3);

    for chunk in &mut chunks {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;

        result.push(ALPHABET[b0 >> 2] as char);
        result.push(ALPHABET[((b0 & 0x03) << 4) | (b1 >> 4)] as char);

        if chunk.len() > 1 {
            result.push(ALPHABET[((b1 & 0x0f) << 2) | (b2 >> 6)] as char);
        } else {
            result.push('=');
        }

        if chunk.len() > 2 {
            result.push(ALPHABET[b2 & 0x3f] as char);
        } else {
            result.push('=');
        }
    }

    result
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new(800, 600)
    }
}
