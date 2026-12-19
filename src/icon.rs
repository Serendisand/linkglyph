use image::imageops::FilterType;
use std::fs::File;
use std::path::{Path, PathBuf};

/// 若输入已是 .ico，直接返回；否则转成多尺寸 ICO 并返回临时文件路径。
/// 任何失败都会返回 Err，调用方据此禁止应用。
pub fn ensure_ico(input: &Path) -> Result<PathBuf, String> {
    let is_ico = input
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("ico"))
        .unwrap_or(false);

    if is_ico {
        return Ok(input.to_path_buf());
    }

    let img = image::open(input).map_err(|e| format!("open image: {e}"))?;

    let out = std::env::temp_dir().join(format!("linkglyph_{}.ico", std::process::id()));

    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
    for size in [16u32, 24, 32, 48, 64, 256] {
        let resized = img.resize_exact(size, size, FilterType::Lanczos3);
        let rgba = resized.to_rgba8();
        let icon_image = ico::IconImage::from_rgba_data(size, size, rgba.into_raw());
        let entry = ico::IconDirEntry::encode(&icon_image)
            .map_err(|e| format!("encode ico: {e}"))?;
        icon_dir.add_entry(entry);
    }

    let mut file = File::create(&out).map_err(|e| format!("create ico: {e}"))?;
    icon_dir
        .write(&mut file)
        .map_err(|e| format!("write ico: {e}"))?;

    Ok(out)
}