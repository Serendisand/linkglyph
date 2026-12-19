mod i18n;
mod icon;
mod shortcut;

use fltk::enums::{Align, FrameType};
use fltk::{app, button::Button, frame::Frame, prelude::*, window::Window};
use i18n::Lang;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

/// 状态栏消息以结构化形式保存，切换语言时可重新渲染。
enum Message {
    None,
    Applied,
    NoLnk,
    NoIcon,
    ErrorLnk(String),
    ErrorIcon(String),
    ErrorApply(String),
}

fn message_text(msg: &Message, lang: Lang) -> String {
    match msg {
        Message::None => String::new(),
        Message::Applied => lang.tr("applied").to_string(),
        Message::NoLnk => lang.tr("no_lnk").to_string(),
        Message::NoIcon => lang.tr("no_icon").to_string(),
        Message::ErrorLnk(d) => format!("{}: {d}", lang.tr("error_lnk")),
        Message::ErrorIcon(d) => format!("{}: {d}", lang.tr("error_icon")),
        Message::ErrorApply(d) => format!("{}: {d}", lang.tr("error_apply")),
    }
}

struct State {
    lang: Lang,
    lnk: Option<PathBuf>,
    icon: Option<PathBuf>,
    target: Option<PathBuf>,
    message: Message,
}

fn main() {
    let app = app::App::default();
    let mut wind = Window::new(140, 140, 560, 400, "LinkGlyph");
    wind.set_color(fltk::enums::Color::White);

    // ---------- 控件 ----------
    let mut title = Frame::new(20, 15, 420, 30, "LinkGlyph");
    title.set_label_size(18);
    title.set_align(Align::Left | Align::Inside);
    title.set_frame(FrameType::NoBox);

    let mut lang_btn = Button::new(460, 15, 80, 30, "English");

    let mut select_lnk = Button::new(20, 65, 520, 40, "Select Shortcut");
    let mut lnk_label = Frame::new(20, 110, 520, 22, "No shortcut selected");
    lnk_label.set_align(Align::Left | Align::Inside);
    lnk_label.set_frame(FrameType::NoBox);

    let mut target_label = Frame::new(20, 134, 520, 22, "");
    target_label.set_align(Align::Left | Align::Inside);
    target_label.set_frame(FrameType::NoBox);

    let mut select_icon = Button::new(20, 175, 520, 40, "Select Icon File");
    let mut icon_label = Frame::new(20, 220, 520, 22, "No icon selected");
    icon_label.set_align(Align::Left | Align::Inside);
    icon_label.set_frame(FrameType::NoBox);

    let mut apply_btn = Button::new(20, 260, 520, 48, "Apply Icon");
    let mut message_label = Frame::new(20, 320, 520, 50, "");
    message_label.set_align(Align::Left | Align::Inside | Align::Wrap);
    message_label.set_frame(FrameType::NoBox);

    // ---------- 共享状态 ----------
    let state = Rc::new(RefCell::new(State {
        lang: Lang::Zh,
        lnk: None,
        icon: None,
        target: None,
        message: Message::None,
    }));

    // 初始中文文案
    {
        let s = state.borrow();
        title.set_label(s.lang.tr("title"));
        select_lnk.set_label(s.lang.tr("select_lnk"));
        select_icon.set_label(s.lang.tr("select_icon"));
        apply_btn.set_label(s.lang.tr("apply"));
        lang_btn.set_label(s.lang.tr("lang"));
        lnk_label.set_label(s.lang.tr("no_lnk"));
        icon_label.set_label(s.lang.tr("no_icon"));
    }

    // ---------- 语言切换 ----------
    {
        let state = state.clone();
        let mut title_c = title.clone();
        let mut select_lnk_c = select_lnk.clone();
        let mut select_icon_c = select_icon.clone();
        let mut apply_btn_c = apply_btn.clone();
        let mut lang_btn_c = lang_btn.clone();
        let mut lnk_label_c = lnk_label.clone();
        let mut icon_label_c = icon_label.clone();
        let mut target_label_c = target_label.clone();
        let mut message_label_c = message_label.clone();

        lang_btn.set_callback(move |_| {
            let mut s = state.borrow_mut();
            s.lang.toggle();
            let lang = s.lang;

            title_c.set_label(lang.tr("title"));
            select_lnk_c.set_label(lang.tr("select_lnk"));
            select_icon_c.set_label(lang.tr("select_icon"));
            apply_btn_c.set_label(lang.tr("apply"));
            lang_btn_c.set_label(lang.tr("lang"));

            if let Some(lnk) = &s.lnk {
                lnk_label_c.set_label(&lnk.display().to_string());
            } else {
                lnk_label_c.set_label(lang.tr("no_lnk"));
            }

            if let Some(t) = &s.target {
                target_label_c.set_label(&format!("{}: {}", lang.tr("target"), t.display()));
            } else {
                target_label_c.set_label("");
            }

            if let Some(ico) = &s.icon {
                icon_label_c.set_label(&format!("{}: {}", lang.tr("source"), ico.display()));
            } else {
                icon_label_c.set_label(lang.tr("no_icon"));
            }

            message_label_c.set_label(&message_text(&s.message, lang));
        });
    }

    // ---------- 选择快捷方式 ----------
    {
        let state = state.clone();
        let mut lnk_label_c = lnk_label.clone();
        let mut target_label_c = target_label.clone();
        let mut message_label_c = message_label.clone();

        select_lnk.set_callback(move |_| {
            if let Some(p) = rfd::FileDialog::new()
                .add_filter("Shortcut", &["lnk"])
                .pick_file()
            {
                let mut s = state.borrow_mut();
                let lang = s.lang;
                match shortcut::load(&p) {
                    Ok(info) => {
                        s.lnk = Some(info.path.clone());
                        s.target = info.target.clone();
                        s.message = Message::None;

                        lnk_label_c.set_label(&info.path.display().to_string());
                        if let Some(t) = &info.target {
                            target_label_c.set_label(&format!(
                                "{}: {}",
                                lang.tr("target"),
                                t.display()
                            ));
                        } else {
                            target_label_c.set_label("");
                        }
                        message_label_c.set_label("");
                    }
                    Err(e) => {
                        // 读取失败则清空旧选择，避免误应用到上一个快捷方式
                        s.lnk = None;
                        s.target = None;
                        s.message = Message::ErrorLnk(e);

                        lnk_label_c.set_label(lang.tr("no_lnk"));
                        target_label_c.set_label("");
                        message_label_c.set_label(&message_text(&s.message, lang));
                    }
                }
            }
        });
    }

    // ---------- 选择图标 ----------
    {
        let state = state.clone();
        let mut icon_label_c = icon_label.clone();
        let mut message_label_c = message_label.clone();

        select_icon.set_callback(move |_| {
            if let Some(p) = rfd::FileDialog::new()
                .add_filter(
                    "Image",
                    &["ico", "png", "jpg", "jpeg", "bmp", "gif", "webp", "tiff"],
                )
                .pick_file()
            {
                let mut s = state.borrow_mut();
                let lang = s.lang;
                match icon::ensure_ico(&p) {
                    Ok(ico_path) => {
                        s.icon = Some(ico_path.clone());
                        s.message = Message::None;
                        icon_label_c.set_label(&format!(
                            "{}: {}",
                            lang.tr("source"),
                            ico_path.display()
                        ));
                        message_label_c.set_label("");
                    }
                    Err(e) => {
                        s.icon = None;
                        s.message = Message::ErrorIcon(e);
                        icon_label_c.set_label(lang.tr("no_icon"));
                        message_label_c.set_label(&message_text(&s.message, lang));
                    }
                }
            }
        });
    }

    // ---------- 应用 ----------
    {
        let state = state.clone();
        let mut message_label_c = message_label.clone();

        apply_btn.set_callback(move |_| {
            let mut s = state.borrow_mut();
            let lang = s.lang;
            s.message = match (&s.lnk, &s.icon) {
                (Some(lnk), Some(ico)) => match shortcut::apply_icon(lnk, ico) {
                    Ok(()) => Message::Applied,
                    Err(e) => Message::ErrorApply(e),
                },
                (None, _) => Message::NoLnk,
                (_, None) => Message::NoIcon,
            };
            message_label_c.set_label(&message_text(&s.message, lang));
        });
    }

    wind.end();
    wind.show();
    if let Err(e) = app.run() {
        eprintln!("LinkGlyph: {e}");
    }
}
