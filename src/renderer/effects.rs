//! Post-processing effects for PicScript

use image::{Rgba, RgbaImage};
use rand::Rng;
use std::collections::HashMap;

/// Apply blur effect
pub fn apply_blur(img: &mut RgbaImage, radius: u32) {
    if radius == 0 {
        return;
    }

    let width = img.width();
    let height = img.height();
    let mut output = RgbaImage::new(width, height);

    let kernel_size = (radius * 2 + 1) as i32;
    let kernel_area = (kernel_size * kernel_size) as f64;

    for y in 0..height {
        for x in 0..width {
            let mut r_sum = 0.0;
            let mut g_sum = 0.0;
            let mut b_sum = 0.0;
            let mut a_sum = 0.0;

            for ky in -(radius as i32)..=(radius as i32) {
                for kx in -(radius as i32)..=(radius as i32) {
                    let sx = (x as i32 + kx).clamp(0, width as i32 - 1) as u32;
                    let sy = (y as i32 + ky).clamp(0, height as i32 - 1) as u32;
                    let pixel = img.get_pixel(sx, sy);
                    r_sum += pixel[0] as f64;
                    g_sum += pixel[1] as f64;
                    b_sum += pixel[2] as f64;
                    a_sum += pixel[3] as f64;
                }
            }

            output.put_pixel(
                x,
                y,
                Rgba([
                    (r_sum / kernel_area) as u8,
                    (g_sum / kernel_area) as u8,
                    (b_sum / kernel_area) as u8,
                    (a_sum / kernel_area) as u8,
                ]),
            );
        }
    }

    *img = output;
}

/// Apply noise effect
pub fn apply_noise(img: &mut RgbaImage, amount: f64) {
    let mut rng = rand::thread_rng();
    let noise_range = (amount * 255.0) as i32;

    for pixel in img.pixels_mut() {
        if pixel[3] > 0 {
            let noise_r = rng.gen_range(-noise_range..=noise_range);
            let noise_g = rng.gen_range(-noise_range..=noise_range);
            let noise_b = rng.gen_range(-noise_range..=noise_range);

            pixel[0] = (pixel[0] as i32 + noise_r).clamp(0, 255) as u8;
            pixel[1] = (pixel[1] as i32 + noise_g).clamp(0, 255) as u8;
            pixel[2] = (pixel[2] as i32 + noise_b).clamp(0, 255) as u8;
        }
    }
}

/// Apply grayscale effect
pub fn apply_grayscale(img: &mut RgbaImage) {
    for pixel in img.pixels_mut() {
        let gray =
            (0.299 * pixel[0] as f64 + 0.587 * pixel[1] as f64 + 0.114 * pixel[2] as f64) as u8;
        pixel[0] = gray;
        pixel[1] = gray;
        pixel[2] = gray;
    }
}

/// Apply invert effect
pub fn apply_invert(img: &mut RgbaImage) {
    for pixel in img.pixels_mut() {
        pixel[0] = 255 - pixel[0];
        pixel[1] = 255 - pixel[1];
        pixel[2] = 255 - pixel[2];
    }
}

/// Apply brightness effect
pub fn apply_brightness(img: &mut RgbaImage, value: f64) {
    let factor = value.max(0.0);

    for pixel in img.pixels_mut() {
        pixel[0] = ((pixel[0] as f64 * factor).min(255.0)) as u8;
        pixel[1] = ((pixel[1] as f64 * factor).min(255.0)) as u8;
        pixel[2] = ((pixel[2] as f64 * factor).min(255.0)) as u8;
    }
}

/// Apply contrast effect
pub fn apply_contrast(img: &mut RgbaImage, value: f64) {
    let factor = value.max(0.0);

    for pixel in img.pixels_mut() {
        let r =
            ((((pixel[0] as f64 / 255.0) - 0.5) * factor + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
        let g =
            ((((pixel[1] as f64 / 255.0) - 0.5) * factor + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
        let b =
            ((((pixel[2] as f64 / 255.0) - 0.5) * factor + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
        pixel[0] = r;
        pixel[1] = g;
        pixel[2] = b;
    }
}

/// Apply drop shadow effect
pub fn apply_drop_shadow(
    img: &mut RgbaImage,
    offset_x: i32,
    offset_y: i32,
    blur_radius: u32,
    color: &Rgba<u8>,
) {
    let width = img.width();
    let height = img.height();

    // Create shadow layer
    let mut shadow = RgbaImage::new(width, height);

    for y in 0..height {
        for x in 0..width {
            let pixel = img.get_pixel(x, y);
            if pixel[3] > 0 {
                // Calculate shadow position
                let sx = (x as i32 + offset_x) as u32;
                let sy = (y as i32 + offset_y) as u32;

                if sx < width && sy < height {
                    let shadow_alpha = (pixel[3] as f64 * (color[3] as f64 / 255.0)) as u8;
                    shadow.put_pixel(sx, sy, Rgba([color[0], color[1], color[2], shadow_alpha]));
                }
            }
        }
    }

    // Blur the shadow
    if blur_radius > 0 {
        apply_blur(&mut shadow, blur_radius);
    }

    // Composite: shadow behind original
    let mut result = RgbaImage::new(width, height);

    // Draw shadow first
    for y in 0..height {
        for x in 0..width {
            let shadow_pixel = shadow.get_pixel(x, y);
            if shadow_pixel[3] > 0 {
                result.put_pixel(x, y, *shadow_pixel);
            }
        }
    }

    // Draw original on top
    for y in 0..height {
        for x in 0..width {
            let orig_pixel = img.get_pixel(x, y);
            if orig_pixel[3] > 0 {
                let dst = result.get_pixel(x, y);
                let alpha = orig_pixel[3] as f64 / 255.0;
                result.put_pixel(
                    x,
                    y,
                    Rgba([
                        (orig_pixel[0] as f64 * alpha + dst[0] as f64 * (1.0 - alpha)) as u8,
                        (orig_pixel[1] as f64 * alpha + dst[1] as f64 * (1.0 - alpha)) as u8,
                        (orig_pixel[2] as f64 * alpha + dst[2] as f64 * (1.0 - alpha)) as u8,
                        orig_pixel[3].max(dst[3]),
                    ]),
                );
            }
        }
    }

    *img = result;
}

/// Process effect by name
pub fn process_effect(img: &mut RgbaImage, name: &str, properties: &HashMap<String, f64>) {
    match name {
        "blur" => {
            let radius = properties.get("radius").copied().unwrap_or(5.0) as u32;
            apply_blur(img, radius);
        }
        "noise" => {
            let amount = properties.get("amount").copied().unwrap_or(0.1);
            apply_noise(img, amount);
        }
        "grayscale" => {
            apply_grayscale(img);
        }
        "invert" => {
            apply_invert(img);
        }
        "brightness" => {
            let value = properties.get("value").copied().unwrap_or(1.0);
            apply_brightness(img, value);
        }
        "contrast" => {
            let value = properties.get("value").copied().unwrap_or(1.0);
            apply_contrast(img, value);
        }
        "drop_shadow" => {
            let x = properties.get("x").copied().unwrap_or(5.0) as i32;
            let y = properties.get("y").copied().unwrap_or(5.0) as i32;
            let blur = properties.get("blur").copied().unwrap_or(10.0) as u32;
            // Default shadow color is black
            let shadow_color = Rgba([0, 0, 0, 128]);
            apply_drop_shadow(img, x, y, blur, &shadow_color);
        }
        _ => {
            // Unknown effect, skip
        }
    }
}
