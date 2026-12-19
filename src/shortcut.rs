use lnks::Shortcut;
use std::path::{Path, PathBuf};

pub struct ShortcutInfo {
    pub path: PathBuf,
    pub target: Option<PathBuf>,
}

pub fn load(path: &Path) -> Result<ShortcutInfo, String> {
    let shortcut = Shortcut::load(path).map_err(|e| format!("load: {e}"))?;

    let target = shortcut
        .target_path
        .as_ref()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);

    Ok(ShortcutInfo {
        path: path.to_path_buf(),
        target,
    })
}

pub fn apply_icon(shortcut_path: &Path, icon_path: &Path) -> Result<(), String> {
    if !icon_path.is_file() {
        return Err(format!("icon not found: {}", icon_path.display()));
    }

    let icon_abs = std::path::absolute(icon_path).map_err(|e| format!("resolve icon: {e}"))?;

    let mut shortcut = Shortcut::load(shortcut_path).map_err(|e| format!("load: {e}"))?;

    shortcut.icon = Some(lnks::Icon {
        path: icon_abs.to_string_lossy().into_owned(),
        index: 0,
    });

    shortcut
        .save(shortcut_path)
        .map_err(|e| format!("save: {e}"))
}
