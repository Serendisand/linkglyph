use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::{ERROR_CANCELLED, HRESULT, RPC_E_CHANGED_MODE};
use windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile,
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, STGM_READ, STGM_READWRITE,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, IShellLinkW, ShellLink, FOS_FILEMUSTEXIST, FOS_FLAGS,
    FOS_FORCEFILESYSTEM, FOS_NODEREFERENCELINKS, SIGDN_FILESYSPATH, SLGP_RAWPATH,
};

pub struct ShortcutInfo {
    pub path: PathBuf,
    pub target: Option<PathBuf>,
}

/// 在调用线程上确保 STA COM 已初始化；若已被其他模式初始化则复用、不释放。
struct ComGuard {
    initialized: bool,
}

impl ComGuard {
    fn new() -> Result<Self, String> {
        unsafe {
            match CoInitializeEx(None, COINIT_APARTMENTTHREADED) {
                Ok(()) => Ok(ComGuard { initialized: true }),
                Err(e) if e.code() == RPC_E_CHANGED_MODE => Ok(ComGuard { initialized: false }),
                Err(e) => Err(format!("CoInitializeEx: {}", err_code(&e))),
            }
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.initialized {
            unsafe { CoUninitialize(); }
        }
    }
}

fn to_wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

fn err_code(e: &windows::core::Error) -> String {
    format!("0x{:08X} ({})", e.code().0, e.message())
}

fn is_cancelled(e: &windows::core::Error) -> bool {
    e.code() == HRESULT::from_win32(ERROR_CANCELLED.0)
}

// ---------- 读取快捷方式 ----------

pub fn load(path: &Path) -> Result<ShortcutInfo, String> {
    let _com = ComGuard::new()?;
    let wide = to_wide(path.as_os_str());
    unsafe {
        let shell_link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("CoCreateInstance(ShellLink): {}", err_code(&e)))?;
        let persist: IPersistFile = shell_link
            .cast()
            .map_err(|e| format!("QueryInterface(IPersistFile): {}", err_code(&e)))?;
        persist
            .Load(PCWSTR(wide.as_ptr()), STGM_READ)
            .map_err(|e| format!("IPersistFile::Load: {}", err_code(&e)))?;

        let mut buf = vec![0u16; 1024];
        let mut find_data: WIN32_FIND_DATAW = std::mem::zeroed();
        shell_link
            .GetPath(&mut buf, &mut find_data, SLGP_RAWPATH.0 as u32)
            .map_err(|e| format!("IShellLinkW::GetPath: {}", err_code(&e)))?;

        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let s = String::from_utf16_lossy(&buf[..len]);
        let target = if s.is_empty() { None } else { Some(PathBuf::from(s)) };

        Ok(ShortcutInfo {
            path: path.to_path_buf(),
            target,
        })
    }
}

// ---------- 写入图标 ----------

pub fn apply_icon(shortcut_path: &Path, icon_path: &Path) -> Result<(), String> {
    if !icon_path.is_file() {
        return Err(format!("icon not found: {}", icon_path.display()));
    }
    let icon_abs =
        std::path::absolute(icon_path).map_err(|e| format!("resolve icon: {e}"))?;

    let _com = ComGuard::new()?;
    let wide_lnk = to_wide(shortcut_path.as_os_str());
    let wide_icon = to_wide(icon_abs.as_os_str());
    unsafe {
        let shell_link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("CoCreateInstance(ShellLink): {}", err_code(&e)))?;
        let persist: IPersistFile = shell_link
            .cast()
            .map_err(|e| format!("QueryInterface(IPersistFile): {}", err_code(&e)))?;
        persist
            .Load(PCWSTR(wide_lnk.as_ptr()), STGM_READWRITE)
            .map_err(|e| format!("IPersistFile::Load: {}", err_code(&e)))?;
        shell_link
            .SetIconLocation(PCWSTR(wide_icon.as_ptr()), 0)
            .map_err(|e| format!("IShellLinkW::SetIconLocation: {}", err_code(&e)))?;
        persist
            .Save(PCWSTR(wide_lnk.as_ptr()), true.into())
            .map_err(|e| format!("IPersistFile::Save: {}", err_code(&e)))?;
    }
    Ok(())
}

// ---------- 文件选择器 ----------

/// 选择 `.lnk`。`allow_folder_lnk == true` 时附加 `FOS_NODEREFERENCELINKS`，
/// 让指向文件夹的快捷方式可以作为一个 `.lnk` 文件被选中，而不是被解引用成目录。
pub fn pick_lnk(title: &str, allow_folder_lnk: bool) -> Result<Option<PathBuf>, String> {
    pick_native(title, &[("Shortcut (.lnk)", "*.lnk")], allow_folder_lnk)
}

/// 选择图标图片。不需要 NODEREFERENCELINKS。
pub fn pick_image(title: &str) -> Result<Option<PathBuf>, String> {
    pick_native(
        title,
        &[(
            "Image",
            "*.ico;*.png;*.jpg;*.jpeg;*.bmp;*.gif;*.webp;*.tiff",
        )],
        false,
    )
}

fn pick_native(
    title: &str,
    filters: &[(&str, &str)],
    allow_folder_lnk: bool,
) -> Result<Option<PathBuf>, String> {
    let _com = ComGuard::new()?;
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
                .map_err(|e| format!("CoCreateInstance(FileOpenDialog): {}", err_code(&e)))?;

        let opts = dialog
            .GetOptions()
            .map_err(|e| format!("IFileDialog::GetOptions: {}", err_code(&e)))?;
        let mut bits = opts.0 | FOS_FORCEFILESYSTEM.0 | FOS_FILEMUSTEXIST.0;
        if allow_folder_lnk {
            bits |= FOS_NODEREFERENCELINKS.0;
        }
        dialog
            .SetOptions(FOS_FLAGS(bits))
            .map_err(|e| format!("IFileDialog::SetOptions: {}", err_code(&e)))?;

        let wtitle = to_wide(OsStr::new(title));
        dialog
            .SetTitle(PCWSTR(wtitle.as_ptr()))
            .map_err(|e| format!("IFileDialog::SetTitle: {}", err_code(&e)))?;

        // SetFileTypes 内部会拷贝内容，但为保险仍持有到 Show 之后。
        let owned: Vec<(Vec<u16>, Vec<u16>)> = filters
            .iter()
            .map(|(name, spec)| (to_wide(OsStr::new(name)), to_wide(OsStr::new(spec))))
            .collect();
        let specs: Vec<COMDLG_FILTERSPEC> = owned
            .iter()
            .map(|(n, s)| COMDLG_FILTERSPEC {
                pszName: PCWSTR(n.as_ptr()),
                pszSpec: PCWSTR(s.as_ptr()),
            })
            .collect();
        dialog
            .SetFileTypes(&specs)
            .map_err(|e| format!("IFileDialog::SetFileTypes: {}", err_code(&e)))?;

        match dialog.Show(None) {
            Ok(()) => {}
            Err(e) if is_cancelled(&e) => return Ok(None),
            Err(e) => return Err(format!("IFileDialog::Show: {}", err_code(&e))),
        }

        let item = dialog
            .GetResult()
            .map_err(|e| format!("IFileDialog::GetResult: {}", err_code(&e)))?;
        let psz = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|e| format!("IShellItem::GetDisplayName: {}", err_code(&e)))?;
        let s = psz
            .to_string()
            .map_err(|e| format!("PWSTR::to_string: {e}"))?;
        CoTaskMemFree(Some(psz.0 as *const _));
        Ok(Some(PathBuf::from(s)))
    }
}