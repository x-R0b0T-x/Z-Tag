use crate::{Result, ZTagError};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use image::imageops::{unsharpen, FilterType};
use image::{DynamicImage, GenericImageView, ImageFormat, RgbaImage};
use serde::{Deserialize, Serialize};
use std::io::Cursor;

pub const TARGET_COVER_SIZE: u32 = 1400;
/// Target maximum PNG weight (TinyPNG-style adaptive quantization): 160 KB.
pub const TARGET_MAX_PNG_BYTES: usize = 160 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverInfo {
    pub width: u32,
    pub height: u32,
    pub size_bytes: usize,
    pub mime: String,
    pub format_label: String,
    pub pic_type_label: String,
    pub data_base64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessedCover {
    pub data_base64: String,
    pub width: u32,
    pub height: u32,
    pub size_bytes: usize,
    pub mime: String,
    pub format_label: String,
    pub orig_width: u32,
    pub orig_height: u32,
    pub orig_size_bytes: usize,
    pub orig_format_label: String,
    pub was_converted: bool,
}

/// Fast header-only dimension & format detection without decoding full pixel buffers.
pub fn inspect_image_header(bytes: &[u8]) -> Option<(u32, u32, &'static str, &'static str)> {
    let cursor = Cursor::new(bytes);
    let reader = image::ImageReader::new(cursor).with_guessed_format().ok()?;
    let fmt = reader.format()?;
    let (w, h) = reader.into_dimensions().ok()?;
    let (mime, label) = match fmt {
        ImageFormat::Png => ("image/png", "PNG"),
        ImageFormat::Jpeg => ("image/jpeg", "JPEG"),
        ImageFormat::WebP => ("image/webp", "WEBP"),
        ImageFormat::Gif => ("image/gif", "GIF"),
        ImageFormat::Bmp => ("image/bmp", "BMP"),
        _ => ("application/octet-stream", "IMAGE"),
    };
    Some((w, h, mime, label))
}

pub fn format_bytes_human(bytes: usize) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{} KB", (bytes + 512) / 1024)
    } else {
        format!("{} B", bytes)
    }
}

/// Fast edge-preserving 3×3 denoise: smooths print/halftone grain on flat areas
/// while preserving crisp lettering and edges where RGB distance exceeds `threshold`.
fn edge_preserving_denoise(src: &RgbaImage, threshold: i32) -> RgbaImage {
    let (w, h) = src.dimensions();
    if w < 3 || h < 3 {
        return src.clone();
    }
    let mut dst = src.clone();
    let src_buf = src.as_raw();
    let dst_buf = dst.as_mut();
    let stride = (w as usize) * 4;

    for y in 1..(h as usize - 1) {
        let row = y * stride;
        for x in 1..(w as usize - 1) {
            let idx = row + x * 4;
            let cr = src_buf[idx] as i32;
            let cg = src_buf[idx + 1] as i32;
            let cb = src_buf[idx + 2] as i32;
            let ca = src_buf[idx + 3];

            let mut sr = 0i32;
            let mut sg = 0i32;
            let mut sb = 0i32;
            let mut count = 0i32;

            for dy in -1isize..=1 {
                let ny = (y as isize + dy) as usize;
                let nrow = ny * stride;
                for dx in -1isize..=1 {
                    let nx = (x as isize + dx) as usize;
                    let nidx = nrow + nx * 4;
                    let nr = src_buf[nidx] as i32;
                    let ng = src_buf[nidx + 1] as i32;
                    let nb = src_buf[nidx + 2] as i32;
                    let dist = (nr - cr).abs() + (ng - cg).abs() + (nb - cb).abs();
                    if dist <= threshold {
                        sr += nr;
                        sg += ng;
                        sb += nb;
                        count += 1;
                    }
                }
            }

            if count > 0 {
                dst_buf[idx] = (sr / count) as u8;
                dst_buf[idx + 1] = (sg / count) as u8;
                dst_buf[idx + 2] = (sb / count) as u8;
                dst_buf[idx + 3] = ca;
            }
        }
    }
    dst
}

fn encode_indexed_png(
    width: u32,
    height: u32,
    palette: &[imagequant::RGBA],
    indices: &[u8],
) -> Result<Vec<u8>> {
    let mut rgb_palette = Vec::with_capacity(palette.len() * 3);
    let mut has_alpha = false;
    for c in palette {
        rgb_palette.push(c.r);
        rgb_palette.push(c.g);
        rgb_palette.push(c.b);
        if c.a < 255 {
            has_alpha = true;
        }
    }

    let mut buf = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut buf, width, height);
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Best);
        encoder.set_palette(rgb_palette);
        if has_alpha {
            let trns: Vec<u8> = palette.iter().map(|c| c.a).collect();
            encoder.set_trns(trns);
        }
        let mut writer = encoder
            .write_header()
            .map_err(|e| ZTagError::OxiPng(e.to_string()))?;
        writer
            .write_image_data(indices)
            .map_err(|e| ZTagError::OxiPng(e.to_string()))?;
    }
    Ok(buf)
}

fn run_tiers(
    pixels: &[imagequant::RGBA],
    width: usize,
    height: usize,
    tiers: &[(u32, f32)],
    opt_opts: &oxipng::Options,
    best_bytes: &mut Option<Vec<u8>>,
) -> Result<bool> {
    for &(max_colors, dithering) in tiers {
        let mut attr = imagequant::new();
        let _ = attr.set_speed(3);
        let _ = attr.set_max_colors(max_colors);
        let _ = attr.set_quality(0, 95);

        let Ok(mut iq_img) = attr.new_image(pixels.to_vec(), width, height, 0.0) else {
            continue;
        };
        let Ok(mut res) = attr.quantize(&mut iq_img) else {
            continue;
        };
        let _ = res.set_dithering_level(dithering);
        let Ok((palette, indices)) = res.remapped(&mut iq_img) else {
            continue;
        };

        let raw_indexed = encode_indexed_png(width as u32, height as u32, &palette, &indices)?;
        let optimized = match oxipng::optimize_from_memory(&raw_indexed, opt_opts) {
            Ok(opt) if opt.len() < raw_indexed.len() => opt,
            Ok(_) => raw_indexed,
            Err(_) => raw_indexed,
        };

        let is_better = best_bytes
            .as_ref()
            .map(|b| optimized.len() < b.len())
            .unwrap_or(true);
        if is_better {
            *best_bytes = Some(optimized);
        }

        if let Some(ref cur) = best_bytes {
            if cur.len() <= TARGET_MAX_PNG_BYTES {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// TinyPNG-style adaptive PNG quantization (libimagequant + optional edge-preserving anti-grain + oxipng Libdeflater lvl 12).
/// Starts at highest perceptual quality (256 colors with dithering) and only steps down / applies subtle
/// edge-preserving smoothing if needed to hit `<= TARGET_MAX_PNG_BYTES` (160 KB).
pub fn quantize_and_compress_png(img: &DynamicImage) -> Result<Vec<u8>> {
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();
    let pixels: Vec<imagequant::RGBA> = rgba
        .pixels()
        .map(|p| imagequant::RGBA::new(p[0], p[1], p[2], p[3]))
        .collect();

    let mut opt_opts = oxipng::Options::from_preset(4);
    opt_opts.strip = oxipng::StripChunks::All;
    opt_opts.bit_depth_reduction = true;
    opt_opts.palette_reduction = true;
    opt_opts.color_type_reduction = true;
    opt_opts.grayscale_reduction = true;
    opt_opts.deflate = oxipng::Deflaters::Libdeflater { compression: 12 };

    let mut best_bytes: Option<Vec<u8>> = None;

    let clean_tiers: &[(u32, f32)] = &[
        (256, 0.55),
        (128, 0.35),
        (80, 0.20),
        (48, 0.10),
        (32, 0.0),
    ];

    let mut hit_target = run_tiers(
        &pixels,
        width as usize,
        height as usize,
        clean_tiers,
        &opt_opts,
        &mut best_bytes,
    )?;

    // Feature 7: if still > 160 KB (typical on grainy 1990s scanned CD covers), run an
    // edge-preserving anti-grain pass so flat regions compress cleanly while lettering stays sharp.
    if !hit_target {
        let denoised = edge_preserving_denoise(&rgba, 36);
        let den_pixels: Vec<imagequant::RGBA> = denoised
            .pixels()
            .map(|p| imagequant::RGBA::new(p[0], p[1], p[2], p[3]))
            .collect();
        let denoise_tiers: &[(u32, f32)] = &[
            (64, 0.20),
            (48, 0.10),
            (32, 0.0),
            (24, 0.0),
            (16, 0.0),
        ];
        hit_target = run_tiers(
            &den_pixels,
            width as usize,
            height as usize,
            denoise_tiers,
            &opt_opts,
            &mut best_bytes,
        )?;
        let _ = hit_target;
    }

    if let Some(best) = best_bytes {
        let mut max_opts = oxipng::Options::max_compression();
        max_opts.strip = oxipng::StripChunks::All;
        max_opts.deflate = oxipng::Deflaters::Libdeflater { compression: 12 };
        if let Ok(final_opt) = oxipng::optimize_from_memory(&best, &max_opts) {
            if final_opt.len() < best.len() {
                return Ok(final_opt);
            }
        }
        return Ok(best);
    }

    // Fallback: straight RGB/RGBA PNG with max lossless oxipng
    let mut png_buf = Vec::new();
    img.write_to(&mut Cursor::new(&mut png_buf), ImageFormat::Png)?;
    oxipng::optimize_from_memory(&png_buf, &opt_opts)
        .map_err(|e| ZTagError::OxiPng(e.to_string()))
}

/// Converts & optimizes cover artwork toward lightweight PNG (`<= 160 KB` via TinyPNG-style imagequant).
pub fn process_cover_bytes_ex(
    raw_bytes: &[u8],
    auto_png_max_1400: bool,
    upscale_if_under: Option<u32>,
) -> Result<ProcessedCover> {
    let orig_size_bytes = raw_bytes.len();
    let (orig_width, orig_height, orig_mime, orig_label) = inspect_image_header(raw_bytes)
        .ok_or_else(|| ZTagError::Other("Unsupported or corrupted image data".to_string()))?;

    if !auto_png_max_1400 && upscale_if_under.is_none() {
        return Ok(ProcessedCover {
            data_base64: BASE64.encode(raw_bytes),
            width: orig_width,
            height: orig_height,
            size_bytes: orig_size_bytes,
            mime: orig_mime.to_string(),
            format_label: orig_label.to_string(),
            orig_width,
            orig_height,
            orig_size_bytes,
            orig_format_label: orig_label.to_string(),
            was_converted: false,
        });
    }

    let img = image::load_from_memory(raw_bytes)?;
    let (w, h) = img.dimensions();
    let max_dim = w.max(h);

    let should_downscale = auto_png_max_1400 && max_dim > TARGET_COVER_SIZE;
    let should_upscale = upscale_if_under
        .map(|thresh| max_dim < thresh)
        .unwrap_or(false);

    let resized = if should_downscale || should_upscale {
        let ratio = w as f64 / h.max(1) as f64;
        let scaled = if (0.95..=1.05).contains(&ratio) {
            img.resize_exact(TARGET_COVER_SIZE, TARGET_COVER_SIZE, FilterType::Lanczos3)
        } else {
            img.resize(TARGET_COVER_SIZE, TARGET_COVER_SIZE, FilterType::Lanczos3)
        };
        if should_upscale {
            DynamicImage::ImageRgba8(unsharpen(&scaled.to_rgba8(), 0.7, 18))
        } else {
            scaled
        }
    } else {
        img
    };

    let (out_w, out_h) = resized.dimensions();

    if orig_mime == "image/png"
        && orig_width == out_w
        && orig_height == out_h
        && orig_size_bytes <= TARGET_MAX_PNG_BYTES
        && !should_upscale
    {
        return Ok(ProcessedCover {
            data_base64: BASE64.encode(raw_bytes),
            width: out_w,
            height: out_h,
            size_bytes: orig_size_bytes,
            mime: "image/png".to_string(),
            format_label: "PNG".to_string(),
            orig_width,
            orig_height,
            orig_size_bytes,
            orig_format_label: orig_label.to_string(),
            was_converted: false,
        });
    }

    let final_bytes = quantize_and_compress_png(&resized)?;

    let (chosen_bytes, was_converted) = if orig_mime == "image/png"
        && orig_width == out_w
        && orig_height == out_h
        && orig_size_bytes <= final_bytes.len()
    {
        (raw_bytes.to_vec(), false)
    } else {
        (final_bytes, true)
    };

    let size_bytes = chosen_bytes.len();
    Ok(ProcessedCover {
        data_base64: BASE64.encode(&chosen_bytes),
        width: out_w,
        height: out_h,
        size_bytes,
        mime: "image/png".to_string(),
        format_label: "PNG".to_string(),
        orig_width,
        orig_height,
        orig_size_bytes,
        orig_format_label: orig_label.to_string(),
        was_converted,
    })
}

pub fn process_cover_bytes(raw_bytes: &[u8], auto_convert_png_1400: bool) -> Result<ProcessedCover> {
    process_cover_bytes_ex(raw_bytes, auto_convert_png_1400, None)
}

/// Upscales any cover smaller than 1400×1400 to crisp sharpened 1400×1400 compressed PNG (`<= 160 KB`).
pub fn upscale_cover_to_1400(raw_bytes: &[u8]) -> Result<ProcessedCover> {
    process_cover_bytes_ex(raw_bytes, true, Some(TARGET_COVER_SIZE))
}

pub fn decode_base64_image(b64: &str) -> Result<Vec<u8>> {
    let cleaned = if let Some(idx) = b64.find(";base64,") {
        &b64[idx + 8..]
    } else {
        b64
    };
    Ok(BASE64.decode(cleaned.trim())?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgb};

    #[test]
    fn resizes_oversized_image_to_1400_png_and_optimizes() {
        let img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_fn(2000, 2000, |x, y| {
            let r = ((x / 16) % 255) as u8;
            let g = ((y / 16) % 255) as u8;
            let b = (((x + y) / 32) % 255) as u8;
            Rgb([r, g, b])
        });
        let mut raw_png = Vec::new();
        DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut raw_png), ImageFormat::Png)
            .unwrap();

        let processed = process_cover_bytes(&raw_png, true).unwrap();
        assert_eq!(processed.width, 1400);
        assert_eq!(processed.height, 1400);
        assert_eq!(processed.mime, "image/png");
        assert!(processed.was_converted);
        assert!(
            processed.size_bytes <= TARGET_MAX_PNG_BYTES,
            "got {} bytes",
            processed.size_bytes
        );
    }

    #[test]
    fn keeps_1000x1000_native_size_as_png() {
        let img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_fn(1000, 1000, |x, y| {
            Rgb([(x % 255) as u8, (y % 255) as u8, 80])
        });
        let mut raw_jpg = Vec::new();
        DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut raw_jpg), ImageFormat::Jpeg)
            .unwrap();

        let processed = process_cover_bytes_ex(&raw_jpg, true, None).unwrap();
        assert_eq!(processed.width, 1000);
        assert_eq!(processed.height, 1000);
        assert_eq!(processed.mime, "image/png");
        assert!(
            processed.size_bytes <= TARGET_MAX_PNG_BYTES,
            "got {} bytes",
            processed.size_bytes
        );
    }

    #[test]
    fn upscales_500x500_to_1400_png_with_sharpening() {
        let img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_fn(500, 500, |x, y| {
            let v = if ((x / 20) + (y / 20)) % 2 == 0 { 220 } else { 40 };
            Rgb([v, 100, 60])
        });
        let mut raw_jpg = Vec::new();
        DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut raw_jpg), ImageFormat::Jpeg)
            .unwrap();

        let processed = upscale_cover_to_1400(&raw_jpg).unwrap();
        assert_eq!(processed.width, 1400);
        assert_eq!(processed.height, 1400);
        assert_eq!(processed.mime, "image/png");
        assert!(processed.was_converted);
        assert!(
            processed.size_bytes <= TARGET_MAX_PNG_BYTES,
            "got {} bytes",
            processed.size_bytes
        );
    }
}
