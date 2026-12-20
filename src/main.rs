#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod icon;
mod shortcut;
mod theme;

use fltk::enums::{Align, ColorDepth, Cursor, Event, FrameType};
use fltk::frame::Frame;
use fltk::image::RgbImage;
use fltk::prelude::*;
use fltk::{app, draw, window::Window};
use i18n::Lang;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use theme::{Fonts, Rgb};

// ---------- 窗口与布局（逻辑像素） ----------
const WIN_W: i32 = 620;
const WIN_H: i32 = 552;

/// 与 build.rs 导出的窗口图标像素尺寸保持一致。
const APP_ICON_SIDE: i32 = 64;
const APP_ICON_RGBA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/app_icon_64.rgba"));

const CARD_X: i32 = 20;
const CARD_Y: i32 = 14;
const CARD_W: i32 = 568;
const CARD_H: i32 = 515;

const CX: i32 = 47; // 主内容左边界
const CW: i32 = 514; // 主内容宽度
const CR: i32 = CX + CW;

const HEAD_Y: i32 = 39;
const MARK: i32 = 52;

const STEP_X: i32 = CX;
const STEP_W: i32 = CW;
const STEP1_Y: i32 = 111;
const STEP1_H: i32 = 130;
const STEP2_Y: i32 = 257;
const STEP2_H: i32 = 138;

const SX: i32 = 66; // 步骤卡片内左边界
const SR: i32 = 542; // 步骤卡片内右边界
const ROW1_1: i32 = 128;
const ROW1_2: i32 = 274;
const CHIP_Y: i32 = 170;
const CHIP_H: i32 = 30;
const TARGET_Y: i32 = 208;
const PREVIEW_Y: i32 = 318;
const PREVIEW_SIDE: i32 = 64;

const APPLY_Y: i32 = 415;
const APPLY_H: i32 = 50;
const STATUS_Y: i32 = 481;
const STATUS_H: i32 = 30;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Control {
    Lang,
    FolderToggle,
    PickLnk,
    PickIcon,
    Apply,
}

#[derive(Clone, Copy)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Rect {
    fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }

    fn inflate(&self, d: i32) -> Rect {
        Rect { x: self.x - d, y: self.y - d, w: self.w + 2 * d, h: self.h + 2 * d }
    }
}

struct Rects {
    lang: Rect,
    folder_toggle: Rect,
    pick_lnk: Rect,
    pick_icon: Rect,
    apply: Rect,
}

fn compute_rects(f: &Fonts, lang: Lang) -> Rects {
    let lang_w = theme::measure(f.bold, 13, lang.tr("lang")) + 28;
    let pick_lnk_w = theme::measure(f.bold, 13, lang.tr("pick_lnk")) + 32;
    let pick_icon_w = theme::measure(f.bold, 13, lang.tr("pick_icon")) + 32;
    let sub_w = theme::measure(f.bold, 12, lang.tr("sub")) + 22;
    let folder_label_w = theme::measure(f.bold, 12, lang.tr("allow_folder"));
    let brand_x = CX + MARK + 14;
    let sub_y = HEAD_Y + 34;
    let toggle_x = brand_x + sub_w + 14;
    let toggle_w = 16 + 8 + folder_label_w;
    Rects {
        lang: Rect { x: CR - lang_w, y: 45, w: lang_w, h: 32 },
        folder_toggle: Rect { x: toggle_x, y: sub_y, w: toggle_w, h: 22 },
        pick_lnk: Rect { x: SR - pick_lnk_w, y: ROW1_1, w: pick_lnk_w, h: 32 },
        pick_icon: Rect { x: SR - pick_icon_w, y: ROW1_2, w: pick_icon_w, h: 32 },
        apply: Rect { x: CX, y: APPLY_Y, w: CW, h: APPLY_H },
    }
}

// ---------- 状态 ----------
enum Message {
    None,
    Applied,
    NoLnk,
    NoIcon,
    FolderDisabled,
    ErrorLnk(String),
    ErrorIcon(String),
    ErrorApply(String),
}

#[derive(Clone, Copy)]
enum MsgKind {
    Ok,
    Err,
}

impl Message {
    fn kind(&self) -> Option<MsgKind> {
        match self {
            Message::None => None,
            Message::Applied => Some(MsgKind::Ok),
            _ => Some(MsgKind::Err),
        }
    }

    fn text(&self, lang: Lang) -> String {
        match self {
            Message::None => String::new(),
            Message::Applied => lang.tr("applied").to_string(),
            Message::NoLnk => lang.tr("need_lnk").to_string(),
            Message::NoIcon => lang.tr("need_icon").to_string(),
            Message::FolderDisabled => lang.tr("folder_disabled").to_string(),
            Message::ErrorLnk(d) => format!("{}: {d}", lang.tr("error_lnk")),
            Message::ErrorIcon(d) => format!("{}: {d}", lang.tr("error_icon")),
            Message::ErrorApply(d) => format!("{}: {d}", lang.tr("error_apply")),
        }
    }
}

struct State {
    lang: Lang,
    fonts: Fonts,
    lnk: Option<PathBuf>,
    target: Option<PathBuf>,
    icon: Option<PathBuf>,
    icon_name: Option<String>,
    preview: Option<RgbImage>,
    message: Message,
    hover: Option<Control>,
    pressed: Option<Control>,
    allow_folder_lnk: bool,
    app_icon: Option<RgbImage>,
}

fn main() {
    let _app = app::App::default().load_system_fonts();
    let fonts = Fonts::load();

    let mut wind = Window::new(0, 0, WIN_W, WIN_H, "LinkGlyph").center_screen();
    wind.set_color(fltk::enums::Color::from_rgb(theme::CREAM.0, theme::CREAM.1, theme::CREAM.2));
    wind.make_resizable(false);

    // 窗口/任务栏图标 + 头部绘制用的同一个应用图标
    let app_icon = RgbImage::new(APP_ICON_RGBA, APP_ICON_SIDE, APP_ICON_SIDE, ColorDepth::Rgba8).ok();
    if let Some(icon) = app_icon.as_ref() {
        wind.set_icon(Some(icon.clone()));
    }

    let mut canvas = Frame::new(0, 0, WIN_W, WIN_H, None);
    canvas.set_frame(FrameType::NoBox);
    canvas.clear_visible_focus();

    let state = Rc::new(RefCell::new(State {
        lang: Lang::Zh,
        fonts,
        lnk: None,
        target: None,
        icon: None,
        icon_name: None,
        preview: None,
        message: Message::None,
        hover: None,
        pressed: None,
        allow_folder_lnk: false,
        app_icon,
    }));

    {
        let state_d = state.clone();
        canvas.draw(move |_| {
            let mut s = state_d.borrow_mut();
            draw_ui(&mut s);
        });
    }

    {
        let state_h = state.clone();
        canvas.handle(move |w, ev| handle_event(w, ev, &state_h));
    }

    wind.end();
    wind.show();
    if let Err(e) = _app.run() {
        // 子系统为 windows 时无控制台，写入日志文件兜底
        if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
            let log = PathBuf::from(dir).join("LinkGlyph").join("error.log");
            let _ = std::fs::create_dir_all(log.parent().unwrap_or(std::path::Path::new(".")));
            let _ = std::fs::write(&log, format!("LinkGlyph: {e}\n"));
        }
    }
}

// ---------- 事件处理 ----------
fn hit_test(s: &State, x: i32, y: i32) -> Option<Control> {
    let r = compute_rects(&s.fonts, s.lang);
    if r.lang.inflate(2).contains(x, y) {
        return Some(Control::Lang);
    }
    if r.folder_toggle.inflate(2).contains(x, y) {
        return Some(Control::FolderToggle);
    }
    if r.pick_lnk.inflate(3).contains(x, y) {
        return Some(Control::PickLnk);
    }
    if r.pick_icon.inflate(3).contains(x, y) {
        return Some(Control::PickIcon);
    }
    // 应用按钮悬停时会上移，命中区跟着放宽
    if r.apply.inflate(4).contains(x, y) {
        return Some(Control::Apply);
    }
    None
}

fn handle_event(w: &mut Frame, ev: Event, state: &Rc<RefCell<State>>) -> bool {
    match ev {
        Event::Enter | Event::Move | Event::Drag => {
            let (x, y) = (app::event_x(), app::event_y());
            let mut s = state.borrow_mut();
            let h = hit_test(&s, x, y);
            if s.hover != h {
                s.hover = h;
                draw::set_cursor(if h.is_some() { Cursor::Hand } else { Cursor::Default });
                drop(s);
                w.redraw();
            }
            true
        }
        Event::Leave => {
            {
                let mut s = state.borrow_mut();
                if s.hover.is_some() || s.pressed.is_some() {
                    s.hover = None;
                    s.pressed = None;
                    drop(s);
                    w.redraw();
                }
            }
            draw::set_cursor(Cursor::Default);
            true
        }
        Event::Push => {
            let (x, y) = (app::event_x(), app::event_y());
            let mut s = state.borrow_mut();
            if let Some(c) = hit_test(&s, x, y) {
                s.pressed = Some(c);
                s.hover = Some(c);
                drop(s);
                w.redraw();
                true
            } else {
                false
            }
        }
        Event::Released => {
            let (x, y) = (app::event_x(), app::event_y());
            let (action, had_pressed) = {
                let mut s = state.borrow_mut();
                let pressed = s.pressed.take();
                let hit = hit_test(&s, x, y);
                let action = match pressed {
                    Some(p) if Some(p) == hit => Some(p),
                    _ => None,
                };
                (action, pressed.is_some())
            };
            if let Some(a) = action {
                perform(a, state, w);
            }
            if had_pressed {
                w.redraw();
            }
            true
        }
        _ => false,
    }
}

fn perform(action: Control, state: &Rc<RefCell<State>>, w: &mut Frame) {
    match action {
        Control::Lang => {
            state.borrow_mut().lang.toggle();
        }
        Control::FolderToggle => {
            let mut s = state.borrow_mut();
            s.allow_folder_lnk = !s.allow_folder_lnk;
        }
        Control::PickLnk => {
            let (lang, allow_folder) = {
                let s = state.borrow();
                (s.lang, s.allow_folder_lnk)
            };
            let title = lang.tr("dlg_lnk_title");
            match shortcut::pick_lnk(title, allow_folder) {
                Ok(Some(p)) => {
                    let result = shortcut::load(&p);
                    let mut s = state.borrow_mut();
                    match result {
                        Ok(info) => {
                            // 兜底：即使文件框已做了 NODEREFERENCELINKS 控制，
                            // 仍检查目标是否为目录，避免误选。
                            let is_folder = info
                                .target
                                .as_ref()
                                .map_or(false, |t| t.is_dir());
                            if is_folder && !allow_folder {
                                s.lnk = None;
                                s.target = None;
                                s.message = Message::FolderDisabled;
                            } else {
                                s.lnk = Some(info.path);
                                s.target = info.target;
                                s.message = Message::None;
                            }
                        }
                        Err(e) => {
                            // 读取失败则清空旧选择，避免误应用到上一个快捷方式
                            s.lnk = None;
                            s.target = None;
                            s.message = Message::ErrorLnk(e);
                        }
                    }
                }
                Ok(None) => {}
                Err(e) => state.borrow_mut().message = Message::ErrorLnk(e),
            }
        }
        Control::PickIcon => {
            let lang = state.borrow().lang;
            let title = lang.tr("dlg_icon_title");
            match shortcut::pick_image(title) {
                Ok(Some(p)) => {
                    let result = icon::ensure_ico(&p);
                    let mut s = state.borrow_mut();
                    match result {
                        Ok(ico_path) => {
                            let preview = icon::preview_rgba(&p).ok().and_then(|(pw, ph, data)| {
                                RgbImage::new(&data, pw as i32, ph as i32, ColorDepth::Rgba8).ok()
                            });
                            s.icon_name = Some(
                                p.file_name()
                                    .map(|n| n.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| p.display().to_string()),
                            );
                            s.icon = Some(ico_path);
                            s.preview = preview;
                            s.message = Message::None;
                        }
                        Err(e) => {
                            s.icon = None;
                            s.icon_name = None;
                            s.preview = None;
                            s.message = Message::ErrorIcon(e);
                        }
                    }
                }
                Ok(None) => {}
                Err(e) => state.borrow_mut().message = Message::ErrorIcon(e),
            }
        }
        Control::Apply => {
            let mut s = state.borrow_mut();
            s.message = match (&s.lnk, &s.icon) {
                (Some(lnk), Some(ico)) => match shortcut::apply_icon(lnk, ico) {
                    Ok(()) => Message::Applied,
                    Err(e) => Message::ErrorApply(e),
                },
                (None, _) => Message::NoLnk,
                (_, None) => Message::NoIcon,
            };
        }
    }
    w.redraw();
}

// ---------- 绘制 ----------
fn draw_ui(s: &mut State) {
    let f = s.fonts;
    let lang = s.lang;
    let rects = compute_rects(&f, lang);

    theme::polka_bg(WIN_W, WIN_H);
    theme::sticker_card(CARD_X, CARD_Y, CARD_W, CARD_H, 24, theme::CARD, 8);

    // ---- 头部 ----
    let (mx, my) = (CX, HEAD_Y);
    if let Some(icon) = s.app_icon.as_mut() {
        icon.draw(mx, my, MARK, MARK);
    } else {
        // fallback：构建期图标缺失时退回旧样式
        theme::round_fill(mx + 4, my + 4, MARK, MARK, 16, theme::INK);
        theme::round_border(mx, my, MARK, MARK, 16, theme::INK, theme::LEMON, 3);
        theme::label(f.bold, 20, "LG", mx, my, MARK, MARK, Align::Center | Align::Inside, theme::INK);
    }

    let brand_x = mx + MARK + 14;
    theme::label(
        f.bold,
        26,
        lang.tr("title"),
        brand_x,
        HEAD_Y - 2,
        320,
        34,
        Align::Left | Align::Inside,
        theme::INK,
    );

    let sub = lang.tr("sub");
    let sub_w = theme::measure(f.bold, 12, sub) + 22;
    let sub_y = HEAD_Y + 34;
    theme::round_border(brand_x, sub_y, sub_w, 22, 11, theme::INK, theme::MINT, 2);
    theme::label(f.bold, 12, sub, brand_x, sub_y, sub_w, 22, Align::Center | Align::Inside, theme::INK);

    folder_toggle(
        rects.folder_toggle,
        s.allow_folder_lnk,
        lang.tr("allow_folder"),
        &f,
        s.hover == Some(Control::FolderToggle),
        s.pressed == Some(Control::FolderToggle),
    );

    small_button(
        rects.lang,
        lang.tr("lang"),
        &f,
        theme::WHITE,
        theme::LEMON,
        s.hover == Some(Control::Lang),
        s.pressed == Some(Control::Lang),
    );

    // ---- 步骤一：快捷方式 ----
    theme::sticker_card(STEP_X, STEP1_Y, STEP_W, STEP1_H, 18, theme::WHITE, 5);
    badge(SX, ROW1_1, "1", &f);
    theme::label(
        f.bold,
        17,
        lang.tr("step_lnk"),
        SX + 32 + 12,
        ROW1_1,
        260,
        32,
        Align::Left | Align::Inside,
        theme::INK,
    );
    small_button(
        rects.pick_lnk,
        lang.tr("pick_lnk"),
        &f,
        theme::MINT,
        theme::MINT_HOVER,
        s.hover == Some(Control::PickLnk),
        s.pressed == Some(Control::PickLnk),
    );

    // 路径 chip
    let chip_max = SR - SX;
    let text_max = chip_max - 24;
    let (chip_text, chip_font, chip_size, chip_color) = match &s.lnk {
        Some(p) => {
            let raw = p.display().to_string();
            (theme::fit(f.mono_bold, 13, &raw, text_max), f.mono_bold, 13, theme::PATH_TEXT)
        }
        None => (lang.tr("no_lnk").to_string(), f.bold, 13, theme::MUTED),
    };
    let chip_w = (theme::measure(chip_font, chip_size, &chip_text) + 24).min(chip_max);
    theme::round_border(SX, CHIP_Y, chip_w, CHIP_H, 10, theme::CHIP_LINE, theme::CHIP_BG, 2);
    theme::label(
        chip_font,
        chip_size,
        &chip_text,
        SX + 12,
        CHIP_Y,
        chip_w - 24,
        CHIP_H,
        Align::Left | Align::Inside,
        chip_color,
    );

    // 目标行（仅在已选快捷方式且有目标路径时显示）
    if let Some(t) = &s.target {
        let tl = lang.tr("target");
        let pw = theme::measure(f.bold, 11, tl) + 18;
        theme::round_border(SX, TARGET_Y, pw, 20, 10, theme::INK, theme::CORAL, 2);
        theme::label(f.bold, 11, tl, SX, TARGET_Y, pw, 20, Align::Center | Align::Inside, theme::WHITE);
        let raw = t.display().to_string();
        let max_w = SR - (SX + pw + 8);
        let shown = theme::fit(f.mono, 12, &raw, max_w);
        theme::label(
            f.mono,
            12,
            &shown,
            SX + pw + 8,
            TARGET_Y,
            max_w,
            20,
            Align::Left | Align::Inside,
            theme::TARGET_TEXT,
        );
    }

    // ---- 步骤二：图标文件 ----
    theme::sticker_card(STEP_X, STEP2_Y, STEP_W, STEP2_H, 18, theme::WHITE, 5);
    badge(SX, ROW1_2, "2", &f);
    theme::label(
        f.bold,
        17,
        lang.tr("step_icon"),
        SX + 32 + 12,
        ROW1_2,
        260,
        32,
        Align::Left | Align::Inside,
        theme::INK,
    );
    small_button(
        rects.pick_icon,
        lang.tr("pick_icon"),
        &f,
        theme::MINT,
        theme::MINT_HOVER,
        s.hover == Some(Control::PickIcon),
        s.pressed == Some(Control::PickIcon),
    );

    // 图标预览框
    theme::round_fill(SX + 3, PREVIEW_Y + 3, PREVIEW_SIDE, PREVIEW_SIDE, 16, theme::INK);
    let box_fill = if s.preview.is_some() { theme::WHITE } else { theme::LEMON };
    theme::round_border(SX, PREVIEW_Y, PREVIEW_SIDE, PREVIEW_SIDE, 16, theme::INK, box_fill, 3);
    if let Some(img) = s.preview.as_mut() {
        let inner = PREVIEW_SIDE - 2 * (3 + 6);
        img.draw(SX + 9, PREVIEW_Y + 9, inner, inner);
    } else {
        theme::label(
            f.bold,
            26,
            "?",
            SX,
            PREVIEW_Y,
            PREVIEW_SIDE,
            PREVIEW_SIDE,
            Align::Center | Align::Inside,
            theme::INK,
        );
    }

    let meta_x = SX + PREVIEW_SIDE + 14;
    let meta_w = SR - meta_x;
    match &s.icon_name {
        Some(name) => {
            let shown = theme::fit(f.bold, 14, name, meta_w);
            theme::label(f.bold, 14, &shown, meta_x, PREVIEW_Y + 6, meta_w, 22, Align::Left | Align::Inside, theme::INK);
        }
        None => {
            theme::label(
                f.bold,
                14,
                lang.tr("no_icon"),
                meta_x,
                PREVIEW_Y + 6,
                meta_w,
                22,
                Align::Left | Align::Inside,
                theme::MUTED,
            );
        }
    }
    let hint = theme::fit(f.body, 11, lang.tr("icon_hint"), meta_w);
    theme::label(f.body, 11, &hint, meta_x, PREVIEW_Y + 30, meta_w, 18, Align::Left | Align::Inside, theme::HINT);

    // ---- 应用按钮 ----
    let ap_hover = s.hover == Some(Control::Apply);
    let ap_press = s.pressed == Some(Control::Apply);
    let (dx, dy, shadow) = if ap_press {
        (4, 4, 2)
    } else if ap_hover {
        (-2, -2, 8)
    } else {
        (0, 0, 6)
    };
    let (bx, by) = (rects.apply.x + dx, rects.apply.y + dy);
    let bg = if ap_hover { theme::CORAL_HOVER } else { theme::CORAL };
    theme::round_fill(bx + shadow, by + shadow, rects.apply.w, rects.apply.h, 25, theme::INK);
    theme::round_border(bx, by, rects.apply.w, rects.apply.h, 25, theme::INK, bg, 3);
    theme::label(
        f.bold,
        18,
        lang.tr("apply"),
        bx,
        by + 1,
        rects.apply.w,
        rects.apply.h,
        Align::Center | Align::Inside,
        theme::CORAL_SHADOW,
    );
    theme::label(
        f.bold,
        18,
        lang.tr("apply"),
        bx,
        by,
        rects.apply.w,
        rects.apply.h,
        Align::Center | Align::Inside,
        theme::WHITE,
    );

    // ---- 状态贴纸 ----
    if let Some(kind) = s.message.kind() {
        let (bg, prefix) = match kind {
            MsgKind::Ok => (theme::LEMON, "✓ "),
            MsgKind::Err => (theme::ERR_BG, "! "),
        };
        let text = format!("{prefix}{}", s.message.text(lang));
        let sw = (theme::measure(f.bold, 13, &text) + 36).min(CW);
        let sx = CX + (CW - sw) / 2;
        theme::round_fill(sx + 3, STATUS_Y + 3, sw, STATUS_H, 12, theme::INK);
        theme::round_border(sx, STATUS_Y, sw, STATUS_H, 12, theme::INK, bg, 2);
        let shown = theme::fit(f.bold, 13, &text, sw - 28);
        theme::label(
            f.bold,
            13,
            &shown,
            sx,
            STATUS_Y,
            sw,
            STATUS_H,
            Align::Center | Align::Inside,
            theme::INK,
        );
    }
}

fn badge(x: i32, y: i32, n: &str, f: &Fonts) {
    theme::circle_badge(x + 16, y + 16, 16, theme::INK, theme::LEMON, 3);
    theme::label(f.bold, 15, n, x, y, 32, 32, Align::Center | Align::Inside, theme::INK);
}

fn small_button(r: Rect, text: &str, f: &Fonts, bg: Rgb, hover_bg: Rgb, hover: bool, pressed: bool) {
    let (dx, dy, shadow) = if pressed {
        (2, 2, 1)
    } else if hover {
        (-1, -1, 4)
    } else {
        (0, 0, 3)
    };
    let (x, y) = (r.x + dx, r.y + dy);
    let fill = if hover { hover_bg } else { bg };
    theme::round_fill(x + shadow, y + shadow, r.w, r.h, r.h / 2, theme::INK);
    theme::round_border(x, y, r.w, r.h, r.h / 2, theme::INK, fill, 3);
    let shown = theme::fit(f.bold, 13, text, r.w - 16);
    theme::label(f.bold, 13, &shown, x, y, r.w, r.h, Align::Center | Align::Inside, theme::INK);
}

/// 文件夹快捷方式开关：左侧 checkbox + 文字。
fn folder_toggle(r: Rect, on: bool, label: &str, f: &Fonts, hover: bool, pressed: bool) {
    let box_size = 16;
    let off = if pressed { 1 } else { 0 };
    let bx = r.x + off;
    let by = r.y + (r.h - box_size) / 2 + off;

    if hover && !pressed {
        theme::round_fill(bx + 3, by + 3, box_size, box_size, 4, theme::INK);
    }

    let bg = if on {
        theme::MINT
    } else if hover {
        theme::LEMON
    } else {
        theme::WHITE
    };
    theme::round_border(bx, by, box_size, box_size, 4, theme::INK, bg, 2);

    if on {
        theme::label(
            f.bold,
            12,
            "✓",
            bx,
            by - 2,
            box_size,
            box_size,
            Align::Center | Align::Inside,
            theme::INK,
        );
    }

    theme::label(
        f.bold,
        12,
        label,
        bx + box_size + 8,
        r.y,
        r.w - box_size - 8,
        r.h,
        Align::Left | Align::Inside,
        theme::INK,
    );
}