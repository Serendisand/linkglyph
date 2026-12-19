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
            (Lang::Zh, "title") => "LinkGlyph — 快捷方式图标替换",
            (Lang::Zh, "select_lnk") => "选择快捷方式 (.lnk)",
            (Lang::Zh, "select_icon") => "选择图标文件",
            (Lang::Zh, "apply") => "应用图标",
            (Lang::Zh, "lang") => "English",
            (Lang::Zh, "no_lnk") => "尚未选择快捷方式",
            (Lang::Zh, "no_icon") => "尚未选择图标",
            (Lang::Zh, "applied") => "图标已应用",
            (Lang::Zh, "error_lnk") => "无法读取快捷方式",
            (Lang::Zh, "error_icon") => "图标格式不支持或转换失败，已禁止使用",
            (Lang::Zh, "error_apply") => "写入快捷方式失败",
            (Lang::Zh, "target") => "目标",
            (Lang::Zh, "source") => "图标",

            (Lang::En, "title") => "LinkGlyph — Shortcut Icon Setter",
            (Lang::En, "select_lnk") => "Select Shortcut (.lnk)",
            (Lang::En, "select_icon") => "Select Icon File",
            (Lang::En, "apply") => "Apply Icon",
            (Lang::En, "lang") => "中文",
            (Lang::En, "no_lnk") => "No shortcut selected",
            (Lang::En, "no_icon") => "No icon selected",
            (Lang::En, "applied") => "Icon applied",
            (Lang::En, "error_lnk") => "Failed to read shortcut",
            (Lang::En, "error_icon") => "Unsupported icon format or conversion failed",
            (Lang::En, "error_apply") => "Failed to write shortcut",
            (Lang::En, "target") => "Target",
            (Lang::En, "source") => "Icon",

            _ => "",
        }
    }
}