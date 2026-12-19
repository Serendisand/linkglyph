// 贴纸波普主题：配色、字体解析与自绘基础图元。
use fltk::app;
use fltk::draw;
use fltk::enums::{Align, Color, Font};

pub type Rgb = (u8, u8, u8);

// ---------- 配色 ----------
pub const CREAM: Rgb = (0xff, 0xf1, 0xd6);
pub const POLKA: Rgb = (0xff, 0xb9, 0xa6);
pub const CARD: Rgb = (0xff, 0xfa, 0xf0);
pub const INK: Rgb = (0x1f, 0x1a, 0x17);
pub const WHITE: Rgb = (0xff, 0xff, 0xff);
pub const CORAL: Rgb = (0xff, 0x6a, 0x4d);
pub const CORAL_HOVER: Rgb = (0xff, 0x80, 0x68);
pub const CORAL_SHADOW: Rgb = (0xd8, 0x45, 0x2c);
pub const MINT: Rgb = (0x4f, 0xd1, 0xa5);
pub const MINT_HOVER: Rgb = (0x7f, 0xe6, 0xc4);
pub const LEMON: Rgb = (0xff, 0xd2, 0x3f);
pub const MUTED: Rgb = (0x8b, 0x7d, 0x68);
pub const HINT: Rgb = (0xa3, 0x93, 0x7c);
pub const CHIP_BG: Rgb = (0xf5, 0xec, 0xdb);
pub const CHIP_LINE: Rgb = (0xc9, 0xb9, 0x9a);
pub const PATH_TEXT: Rgb = (0x2a, 0x23, 0x1d);
pub const TARGET_TEXT: Rgb = (0x5c, 0x51, 0x45);
pub const ERR_BG: Rgb = (0xff, 0x9c, 0x9c);
pub const INFO_BG: Rgb = (0xc9, 0xf2, 0xe4);

// ---------- 字体 ----------
#[derive(Clone, Copy)]
pub struct Fonts {
    pub body: Font,
    pub bold: Font,
    pub mono: Font,
    pub mono_bold: Font,
}

impl Fonts {
    /// 枚举系统字体并挑选中文友好 + 圆润的字体，缺失时退回 FLTK 内置字体。
    pub fn load() -> Self {
        let _ = app::fonts();
        let body = find_family(&["Microsoft YaHei UI", "Microsoft YaHei", "SimHei", "PingFang SC"], false)
            .unwrap_or(Font::Helvetica);
        let bold = find_family(&["YouYuan", "Microsoft YaHei UI", "Microsoft YaHei", "SimHei"], true)
            .unwrap_or(Font::HelveticaBold);
        let mono = find_family(&["Cascadia Mono", "Consolas", "Courier New"], false)
            .unwrap_or(Font::Courier);
        let mono_bold = find_family(&["Cascadia Mono", "Consolas", "Courier New"], true)
            .unwrap_or(Font::CourierBold);
        Self { body, bold, mono, mono_bold }
    }
}

/// FLTK 在 Windows 上给系统字体名加了变体前缀：' ' 常规、'B' 粗体。
fn find_family(names: &[&str], bold: bool) -> Option<Font> {
    let tag = if bold { 'B' } else { ' ' };
    for family in names {
        for i in 0..app::font_count() {
            if let Some(raw) = app::font_name(i) {
                let mut it = raw.chars();
                if it.next() == Some(tag) && it.as_str().eq_ignore_ascii_case(family) {
                    return Some(Font::by_index(i));
                }
            }
        }
    }
    None
}

// ---------- 文本 ----------
pub fn measure(font: Font, size: i32, s: &str) -> i32 {
    draw::set_font(font, size);
    draw::width(s).round() as i32
}

pub fn label(font: Font, size: i32, s: &str, x: i32, y: i32, w: i32, h: i32, align: Align, color: Rgb) {
    draw::set_font(font, size);
    set_rgb(color);
    draw::draw_text2(s, x, y, w, h, align);
}

/// 超出宽度时按字符截断并补省略号。
pub fn fit(font: Font, size: i32, s: &str, max_w: i32) -> String {
    if max_w <= 0 {
        return String::new();
    }
    draw::set_font(font, size);
    if draw::width(s) <= max_w as f64 {
        return s.to_string();
    }
    let ell = "…";
    let ell_w = draw::width(ell);
    let mut out = String::new();
    let mut used = 0.0;
    for ch in s.chars() {
        let mut buf = [0u8; 4];
        let cw = draw::width(ch.encode_utf8(&mut buf));
        if used + cw + ell_w > max_w as f64 {
            break;
        }
        out.push(ch);
        used += cw;
    }
    out.push_str(ell);
    out
}

// ---------- 基础图元 ----------
pub fn set_rgb(c: Rgb) {
    draw::set_draw_rgb_color(c.0, c.1, c.2);
}

pub fn fill_rect(x: i32, y: i32, w: i32, h: i32, c: Rgb) {
    set_rgb(c);
    draw::draw_rectf(x, y, w, h);
}

pub fn round_fill(x: i32, y: i32, w: i32, h: i32, r: i32, c: Rgb) {
    if w <= 0 || h <= 0 {
        return;
    }
    set_rgb(c);
    draw::draw_rounded_rectf(x, y, w, h, r.max(1).min(w / 2).min(h / 2));
}

/// 可靠粗描边的圆角块：先用描边色铺满，再填内缩底色。
pub fn round_border(x: i32, y: i32, w: i32, h: i32, r: i32, border: Rgb, fill: Rgb, lw: i32) {
    round_fill(x, y, w, h, r, border);
    round_fill(x + lw, y + lw, w - 2 * lw, h - 2 * lw, (r - lw).max(1), fill);
}

pub fn circle(cx: i32, cy: i32, r: i32, c: Rgb) {
    draw::draw_circle_fill(cx - r, cy - r, r * 2, Color::from_rgb(c.0, c.1, c.2));
}

pub fn circle_badge(cx: i32, cy: i32, r: i32, border: Rgb, fill: Rgb, lw: i32) {
    circle(cx, cy, r, border);
    circle(cx, cy, r - lw, fill);
}

/// 贴纸卡片：硬阴影 + 3px 墨色描边 + 底色。
pub fn sticker_card(x: i32, y: i32, w: i32, h: i32, r: i32, fill: Rgb, shadow: i32) {
    round_fill(x + shadow, y + shadow, w, h, r, INK);
    round_border(x, y, w, h, r, INK, fill, 3);
}

/// 奶油底 + 圆点波点背景。
pub fn polka_bg(w: i32, h: i32) {
    fill_rect(0, 0, w, h, CREAM);
    let step = 26;
    let r = 2;
    let mut y = 12;
    let mut row = 0;
    while y < h + step {
        let mut x = if row % 2 == 0 { 12 } else { 25 };
        while x < w + step {
            circle(x, y, r, POLKA);
            x += step;
        }
        y += step;
        row += 1;
    }
}
