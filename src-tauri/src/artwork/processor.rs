use image::imageops::{crop_imm, FilterType};
use image::{DynamicImage, GenericImageView, ImageFormat};
use std::io::Cursor;
use std::path::Path;

use crate::domain::{AppError, AppResult, ARTWORK_SIZE_PX, MAX_DOWNLOAD_BYTES};

pub fn process_image(bytes: &[u8]) -> AppResult<(Vec<u8>, u32, u32)> {
    if bytes.len() as u64 > MAX_DOWNLOAD_BYTES {
        return Err(AppError::cache("图片超过 10MB 上限"));
    }
    if bytes.len() < 24 {
        return Err(AppError::cache("图片内容过短，无法解码"));
    }
    let img = image::load_from_memory(bytes).map_err(|_| AppError::cache("图片无法解码"))?;
    let (w, h) = img.dimensions();
    if w < 32 || h < 32 {
        return Err(AppError::cache("图片尺寸过小"));
    }
    let square = center_crop_square(&img);
    let resized = square.resize_to_fill(ARTWORK_SIZE_PX, ARTWORK_SIZE_PX, FilterType::Lanczos3);
    let mut out = Vec::new();
    resized
        .write_to(&mut Cursor::new(&mut out), ImageFormat::WebP)
        .map_err(|_| AppError::cache("无法写成 WebP 缓存"))?;
    Ok((out, ARTWORK_SIZE_PX, ARTWORK_SIZE_PX))
}

pub fn center_crop_square(img: &DynamicImage) -> DynamicImage {
    let (w, h) = img.dimensions();
    let side = w.min(h);
    let x = (w - side) / 2;
    let y = (h - side) / 2;
    DynamicImage::ImageRgba8(crop_imm(img, x, y, side, side).to_image())
}

pub fn placeholder_webp(color: [u8; 3], glyph: char) -> AppResult<(Vec<u8>, u32, u32)> {
    let mut img = image::ImageBuffer::from_pixel(
        ARTWORK_SIZE_PX,
        ARTWORK_SIZE_PX,
        image::Rgba([color[0], color[1], color[2], 255]),
    );
    draw_glyph(&mut img, glyph);
    let dynimg = DynamicImage::ImageRgba8(img);
    let mut out = Vec::new();
    dynimg
        .write_to(&mut Cursor::new(&mut out), ImageFormat::WebP)
        .map_err(|_| AppError::cache("无法生成占位图"))?;
    Ok((out, ARTWORK_SIZE_PX, ARTWORK_SIZE_PX))
}

fn draw_glyph(img: &mut image::ImageBuffer<image::Rgba<u8>, Vec<u8>>, glyph: char) {
    let _ = glyph;
    let w = img.width();
    let h = img.height();
    for y in h / 3..h * 2 / 3 {
        for x in w / 3..w * 2 / 3 {
            if (x + y) % 17 < 4 {
                img.put_pixel(x, y, image::Rgba([255, 244, 224, 180]));
            }
        }
    }
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("webp.tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

pub fn parse_demo_color(url: &str) -> Option<[u8; 3]> {
    let hex = url.strip_prefix("demo://color/#")?;
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some([r, g, b])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_tiny_payload() {
        assert!(process_image(&[0, 1, 2]).is_err());
    }

    #[test]
    fn center_crop_makes_square() {
        let img = DynamicImage::new_rgb8(80, 40);
        let cropped = center_crop_square(&img);
        assert_eq!(cropped.width(), cropped.height());
        assert_eq!(cropped.width(), 40);
    }

    #[test]
    fn atomic_write_replaces_cleanly() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a").join("b.webp");
        atomic_write(&path, b"hello").unwrap();
        atomic_write(&path, b"world").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"world");
        assert!(!path.with_extension("webp.tmp").exists());
    }
}
