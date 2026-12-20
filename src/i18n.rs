#[derive(Clone, Copy, PartialEq)]
pub enum Lang {
    Zh,
    En,
}

impl Lang {
    pub fn toggle(&mut self) {
        *self = match *self {
            Lang::Zh => Lang::En,
            Lang::En => Lang::Zh,
        };
    }

    pub fn tr(&self, key: &str) -> &'static str {
        match (*self, key) {
            (Lang::Zh, "title") => "LinkGlyph",
            (Lang::Zh, "sub") => "快捷方式图标替换",
            (Lang::Zh, "lang") => "EN",
            (Lang::Zh, "step_lnk") => "选择快捷方式",
            (Lang::Zh, "step_icon") => "选择图标文件",
            (Lang::Zh, "pick_lnk") => "选择 .lnk",
            (Lang::Zh, "pick_icon") => "选择图片",
            (Lang::Zh, "apply") => "应用图标",
            (Lang::Zh, "no_lnk") => "尚未选择快捷方式",
            (Lang::Zh, "no_icon") => "尚未选择图标",
            (Lang::Zh, "target") => "目标",
            (Lang::Zh, "icon_hint") => "ICO / PNG / JPG / BMP / GIF / WEBP / TIFF",
            (Lang::Zh, "applied") => "图标已应用",
            (Lang::Zh, "need_lnk") => "请先选择快捷方式",
            (Lang::Zh, "need_icon") => "请先选择图标",
            (Lang::Zh, "error_lnk") => "无法读取快捷方式",
            (Lang::Zh, "error_icon") => "图标格式不支持或转换失败",
            (Lang::Zh, "error_apply") => "写入快捷方式失败",
            (Lang::Zh, "dlg_lnk_title") => "选择快捷方式 (.lnk)",
            (Lang::Zh, "dlg_icon_title") => "选择图标文件",
            (Lang::Zh, "allow_folder") => "允许文件夹快捷方式",
            (Lang::Zh, "folder_disabled") => "文件夹快捷方式已关闭",

            (Lang::En, "title") => "LinkGlyph",
            (Lang::En, "sub") => "Shortcut Icon Setter",
            (Lang::En, "lang") => "中文",
            (Lang::En, "step_lnk") => "Select Shortcut",
            (Lang::En, "step_icon") => "Select Icon File",
            (Lang::En, "pick_lnk") => "Choose .lnk",
            (Lang::En, "pick_icon") => "Choose Image",
            (Lang::En, "apply") => "Apply Icon",
            (Lang::En, "no_lnk") => "No shortcut selected",
            (Lang::En, "no_icon") => "No icon selected",
            (Lang::En, "target") => "Target",
            (Lang::En, "icon_hint") => "ICO / PNG / JPG / BMP / GIF / WEBP / TIFF",
            (Lang::En, "applied") => "Icon applied",
            (Lang::En, "need_lnk") => "Select a shortcut first",
            (Lang::En, "need_icon") => "Select an icon first",
            (Lang::En, "error_lnk") => "Failed to read shortcut",
            (Lang::En, "error_icon") => "Unsupported icon format or conversion failed",
            (Lang::En, "error_apply") => "Failed to write shortcut",
            (Lang::En, "dlg_lnk_title") => "Select Shortcut (.lnk)",
            (Lang::En, "dlg_icon_title") => "Select Icon File",
            (Lang::En, "allow_folder") => "Folder shortcuts",
            (Lang::En, "folder_disabled") => "Folder shortcuts are disabled",

            _ => "",
        }
    }
}