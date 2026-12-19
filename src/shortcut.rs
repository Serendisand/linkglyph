use lnk::ShellLink;
use std::path::{Path, PathBuf};

pub struct ShortcutInfo {
    pub path: PathBuf,
    pub target: Option<PathBuf>,
    pub icon: Option<PathBuf>,
}

pub fn load(path: &Path) -> Result<ShortcutInfo, String> {
    let sl = ShellLink::open(path).map_err(|e| format!("open: {e}"))?;

    let target = sl
        .target()
        .map(|s| PathBuf::from(s))
        .filter(|p| !p.as_os_str().is_empty());

    let icon = sl
        .icon_location()
        .map(|s| PathBuf::from(s))
        .filter(|p| !p.as_os_str().is_empty());

    Ok(ShortcutInfo {
        path: path.to_path_buf(),
        target,
        icon,
    })
}

pub fn apply_icon(shortcut_path: &Path, icon_path: &Path) -> Result<(), String> {
    let mut sl = ShellLink::open(shortcut_path).map_err(|e| format!("open: {e}"))?;

    let icon_str = icon_path
        .to_str()
        .ok_or_else(|| "invalid icon path".to_string())?;

    sl.set_icon_location(Some(icon_str.to_string()));
    sl.save(shortcut_path).map_err(|e| format!("save: {e}"))
}
