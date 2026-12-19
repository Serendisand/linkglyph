use lnks::Shortcut;
use std::path::{Path, PathBuf};

pub struct ShortcutInfo {
    pub path: PathBuf,
    pub target: Option<PathBuf>,
    pub icon: Option<PathBuf>,
}

pub fn load(path: &Path) -> Result<ShortcutInfo, String> {
    let shortcut = Shortcut::load(path).map_err(|e| format!("load: {e}"))?;

    let target = shortcut
        .target_path
        .as_ref()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);

    let icon = shortcut
        .icon
        .as_ref()
        .map(|ic| PathBuf::from(&ic.path))
        .filter(|p| !p.as_os_str().is_empty());

    Ok(ShortcutInfo {
        path: path.to_path_buf(),
        target,
        icon,
    })
}

pub fn apply_icon(shortcut_path: &Path, icon_path: &Path) -> Result<(), String> {
    let mut shortcut = Shortcut::load(shortcut_path).map_err(|e| format!("load: {e}"))?;

    shortcut.icon = Some(lnks::Icon {
        path: icon_path.to_string_lossy().into_owned(),
        index: 0,
    });

    shortcut
        .save(shortcut_path)
        .map_err(|e| format!("save: {e}"))
}
