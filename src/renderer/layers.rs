//! Layer composition for PicScript

use image::{Rgba, RgbaImage};

/// Blend modes
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BlendMode {
    Normal,
    Multiply,
    Screen,
    Overlay,
}

impl BlendMode {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "multiply" => BlendMode::Multiply,
            "screen" => BlendMode::Screen,
            "overlay" => BlendMode::Overlay,
            _ => BlendMode::Normal,
        }
    }
}

/// A layer in the composition
pub struct Layer {
    pub name: String,
    pub image: RgbaImage,
    pub opacity: f64,
    pub blend_mode: BlendMode,
    pub mask: Option<String>,
}

impl Layer {
    pub fn new(name: String, width: u32, height: u32) -> Self {
        Self {
            name,
            image: RgbaImage::new(width, height),
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            mask: None,
        }
    }

    pub fn with_opacity(mut self, opacity: f64) -> Self {
        self.opacity = opacity.clamp(0.0, 1.0);
        self
    }

    pub fn with_blend_mode(mut self, mode: BlendMode) -> Self {
        self.blend_mode = mode;
        self
    }

    pub fn with_mask(mut self, mask: String) -> Self {
        self.mask = Some(mask);
        self
    }
}

/// Composite a layer onto a base image
pub fn composite_layer(
    base: &mut RgbaImage,
    layer: &Layer,
    masks: &std::collections::HashMap<String, RgbaImage>,
) {
    let opacity = layer.opacity;
    let blend_mode = layer.blend_mode;

    for y in 0..base.height().min(layer.image.height()) {
        for x in 0..base.width().min(layer.image.width()) {
            let src = layer.image.get_pixel(x, y);

            // Apply mask if present
            let mask_alpha = if let Some(mask_name) = &layer.mask {
                if let Some(mask_img) = masks.get(mask_name) {
                    if x < mask_img.width() && y < mask_img.height() {
                        mask_img.get_pixel(x, y)[3] as f64 / 255.0
                    } else {
                        1.0
                    }
                } else {
                    1.0
                }
            } else {
                1.0
            };

            // Skip fully transparent pixels
            if src[3] == 0 {
                continue;
            }

            let dst = base.get_pixel(x, y);
            let blended = blend_pixels(*src, *dst, blend_mode);

            // Apply opacity and mask
            let final_alpha = (src[3] as f64 / 255.0) * opacity * mask_alpha;
            let result = alpha_blend(blended, *dst, final_alpha);

            base.put_pixel(x, y, result);
        }
    }
}

/// Blend two pixels according to blend mode
fn blend_pixels(src: Rgba<u8>, dst: Rgba<u8>, mode: BlendMode) -> Rgba<u8> {
    match mode {
        BlendMode::Normal => src,
        BlendMode::Multiply => Rgba([
            ((src[0] as f64 * dst[0] as f64) / 255.0) as u8,
            ((src[1] as f64 * dst[1] as f64) / 255.0) as u8,
            ((src[2] as f64 * dst[2] as f64) / 255.0) as u8,
            src[3],
        ]),
        BlendMode::Screen => Rgba([
            (255.0 - (255.0 - src[0] as f64) * (255.0 - dst[0] as f64) / 255.0) as u8,
            (255.0 - (255.0 - src[1] as f64) * (255.0 - dst[1] as f64) / 255.0) as u8,
            (255.0 - (255.0 - src[2] as f64) * (255.0 - dst[2] as f64) / 255.0) as u8,
            src[3],
        ]),
        BlendMode::Overlay => Rgba([
            overlay_channel(src[0], dst[0]),
            overlay_channel(src[1], dst[1]),
            overlay_channel(src[2], dst[2]),
            src[3],
        ]),
    }
}

fn overlay_channel(src: u8, dst: u8) -> u8 {
    let s = src as f64 / 255.0;
    let d = dst as f64 / 255.0;
    let result = if d < 0.5 {
        2.0 * s * d
    } else {
        1.0 - 2.0 * (1.0 - s) * (1.0 - d)
    };
    (result * 255.0) as u8
}

/// Alpha blend source onto destination with given alpha
fn alpha_blend(src: Rgba<u8>, dst: Rgba<u8>, alpha: f64) -> Rgba<u8> {
    Rgba([
        (src[0] as f64 * alpha + dst[0] as f64 * (1.0 - alpha)) as u8,
        (src[1] as f64 * alpha + dst[1] as f64 * (1.0 - alpha)) as u8,
        (src[2] as f64 * alpha + dst[2] as f64 * (1.0 - alpha)) as u8,
        (src[3].max(dst[3])) as u8,
    ])
}
