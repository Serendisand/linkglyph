// 编译期：把 assets/linkglyph.svg 渲染成多尺寸 ICO，嵌入 PE 资源并导出窗口图标像素。
fn main() {
    println!("cargo:rerun-if-changed=assets/linkglyph.svg");
    println!("cargo:rerun-if-changed=build.rs");

    use resvg::usvg;

    const WINDOW_ICON_SIZE: u32 = 64;

    // 1) 解析 SVG
    let svg_data = std::fs::read("assets/linkglyph.svg").expect("read assets/linkglyph.svg");
    let opt = usvg::Options::default();
    let tree = usvg::Tree::from_data(&svg_data, &opt).expect("parse svg");

    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR");

    // 2) 按标准 Windows 图标尺寸渲染并打包为 ICO
    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
    for size in [16u32, 24, 32, 48, 64, 256] {
        let rgba = render_rgba(&tree, size);
        if size == WINDOW_ICON_SIZE {
            // 供运行时设置窗口/任务栏图标（FLTK 默认用系统通用图标）
            let rgba_path = format!("{out_dir}/app_icon_{size}.rgba");
            std::fs::write(&rgba_path, &rgba).expect("write app icon rgba");
        }
        let img = ico::IconImage::from_rgba_data(size, size, rgba);
        let entry = ico::IconDirEntry::encode(&img).expect("encode ico entry");
        icon_dir.add_entry(entry);
    }

    let ico_path = format!("{out_dir}/linkglyph.ico");
    let mut f = std::fs::File::create(&ico_path).expect("create ico file");
    icon_dir.write(&mut f).expect("write ico");
    drop(f);

    // 3) 仅 Windows 目标：通过 winres 把图标和发布者信息写入 PE 资源
    //    （build 脚本本身跑在宿主上，需看 CARGO_CFG_TARGET_OS 而非 cfg!）
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut res = winres::WindowsResource::new();
    res.set_icon(&ico_path);
    res.set("CompanyName", "Serenedisand");
    res.set("ProductName", "LinkGlyph");
    res.set("FileDescription", "LinkGlyph — minimal Windows shortcut icon setter");
    res.set("LegalCopyright", "MIT License © Serenedisand");
    res.set("OriginalFilename", "LinkGlyph.exe");
    res.compile().expect("winres compile");
}

/// 渲染为直通 alpha 的 RGBA 像素（tiny-skia 输出预乘 alpha，需还原）。
fn render_rgba(tree: &resvg::usvg::Tree, size: u32) -> Vec<u8> {
    use resvg::tiny_skia;

    let mut pixmap = tiny_skia::Pixmap::new(size, size).expect("create pixmap");
    let sx = size as f32 / tree.size().width();
    let sy = size as f32 / tree.size().height();
    let ts = tiny_skia::Transform::from_scale(sx, sy);
    resvg::render(tree, ts, &mut pixmap.as_mut());

    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for px in pixmap.pixels() {
        let c = px.demultiply();
        out.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    out
}