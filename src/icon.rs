use image::imageops::FilterType;
use image::{DynamicImage, Rgba, RgbaImage};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

const ICON_SIZES: [u32; 6] = [16, 24, 32, 48, 64, 256];
const PREVIEW_SIDE: u32 = 64;

/// 校验或转换图片为多尺寸 ICO，并持久化到应用图标缓存目录。
/// 任何失败都会返回 Err，调用方据此禁止应用。
pub fn ensure_ico(input: &Path) -> Result<PathBuf, String> {
    let bytes = fs::read(input).map_err(|e| format!("read image: {e}"))?;

    if is_ico(input) {
        validate_ico(&bytes)?;
        return store(&cache_dir()?, fnv1a64(&bytes), &bytes);
    }

    let img = image::load_from_memory(&bytes).map_err(|e| format!("decode image: {e}"))?;
    let ico_bytes = build_ico(&img)?;
    store(&cache_dir()?, fnv1a64(&ico_bytes), &ico_bytes)
}

/// 生成界面预览用 RGBA 数据：64x64 透明画布，等比居中。
pub fn preview_rgba(input: &Path) -> Result<(u32, u32, Vec<u8>), String> {
    let bytes = fs::read(input).map_err(|e| format!("read image: {e}"))?;

    let img = if is_ico(input) {
        let dir = ico::IconDir::read(Cursor::new(&bytes)).map_err(|e| format!("invalid ico: {e}"))?;
        let entry = dir
            .entries()
            .iter()
            .max_by_key(|e| e.width() * e.height())
            .ok_or_else(|| "invalid ico: no entries".to_string())?;
        let icon = entry.decode().map_err(|e| format!("decode ico: {e}"))?;
        let rgba = RgbaImage::from_raw(icon.width(), icon.height(), icon.rgba_data().to_vec())
            .ok_or_else(|| "decode ico: bad pixel data".to_string())?;
        DynamicImage::ImageRgba8(rgba)
    } else {
        image::load_from_memory(&bytes).map_err(|e| format!("decode image: {e}"))?
    };

    let canvas = fit_square(&img, PREVIEW_SIDE);
    Ok((PREVIEW_SIDE, PREVIEW_SIDE, canvas.into_raw()))
}

fn is_ico(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("ico"))
        .unwrap_or(false)
}

/// 校验 ICO 文件至少包含一个可解析的条目，防止坏文件直接透传。
fn validate_ico(bytes: &[u8]) -> Result<(), String> {
    let dir = ico::IconDir::read(Cursor::new(bytes)).map_err(|e| format!("invalid ico: {e}"))?;
    if dir.entries().is_empty() {
        return Err("invalid ico: no entries".to_string());
    }
    Ok(())
}

fn build_ico(img: &DynamicImage) -> Result<Vec<u8>, String> {
    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
    for size in ICON_SIZES {
        let canvas = fit_square(img, size);
        let icon_image = ico::IconImage::from_rgba_data(size, size, canvas.into_raw());
        let entry = ico::IconDirEntry::encode(&icon_image).map_err(|e| format!("encode ico: {e}"))?;
        icon_dir.add_entry(entry);
    }

    let mut out = Vec::new();
    icon_dir.write(&mut Cursor::new(&mut out)).map_err(|e| format!("write ico: {e}"))?;
    Ok(out)
}

/// 等比缩放并居中贴到透明方形画布，避免非正方形图片被拉伸。
fn fit_square(img: &DynamicImage, size: u32) -> RgbaImage {
    let rgba = img.to_rgba8();
    let (w, h) = (rgba.width().max(1), rgba.height().max(1));
    let scale = (size as f32 / w as f32).min(size as f32 / h as f32);
    let nw = ((w as f32 * scale).round() as u32).clamp(1, size);
    let nh = ((h as f32 * scale).round() as u32).clamp(1, size);

    let resized = DynamicImage::ImageRgba8(rgba)
        .resize_exact(nw, nh, FilterType::Lanczos3)
        .to_rgba8();

    let mut canvas = RgbaImage::from_pixel(size, size, Rgba([0, 0, 0, 0]));
    image::imageops::overlay(
        &mut canvas,
        &resized,
        ((size - nw) / 2) as i64,
        ((size - nh) / 2) as i64,
    );
    canvas
}

/// 图标缓存目录：%LOCALAPPDATA%\LinkGlyph\icons，缺失时退回系统临时目录。
fn cache_dir() -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("LinkGlyph").join("icons");
    fs::create_dir_all(&dir).map_err(|e| format!("create icon dir: {e}"))?;
    Ok(dir)
}

/// 按内容哈希落盘（同名即复用），先写临时文件再原子重命名。
fn store(dir: &Path, key: u64, bytes: &[u8]) -> Result<PathBuf, String> {
    let path = dir.join(format!("{key:016x}.ico"));
    if path.is_file() {
        return Ok(path);
    }

    let tmp = dir.join(format!("{key:016x}.{}.tmp", std::process::id()));
    fs::write(&tmp, bytes).map_err(|e| format!("write ico: {e}"))?;
    if let Err(e) = fs::rename(&tmp, &path) {
        let _ = fs::remove_file(&tmp);
        if !path.is_file() {
            return Err(format!("save ico: {e}"));
        }
    }
    Ok(path)
}

fn fnv1a64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in data {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}
