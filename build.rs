// 编译期：把 assets/linkglyph.svg 渲染成多尺寸 ICO，并通过 winres 嵌入 exe 资源。
fn main() {
    println!("cargo:rerun-if-changed=assets/linkglyph.svg");
    println!("cargo:rerun-if-changed=build.rs");

    if !cfg!(target_os = "windows") {
        return;
    }

    use resvg::{tiny_skia, usvg};

    // 1) 解析 SVG
    let svg_data = std::fs::read("assets/linkglyph.svg").expect("read assets/linkglyph.svg");
    let opt = usvg::Options::default();
    let tree = usvg::Tree::from_data(&svg_data, &opt).expect("parse svg");

    // 2) 按标准 Windows 图标尺寸渲染并打包为 ICO
    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
    for size in [16u32, 24, 32, 48, 64, 256] {
        let mut pixmap = tiny_skia::Pixmap::new(size, size).expect("create pixmap");
        let sx = size as f32 / tree.size().width();
        let sy = size as f32 / tree.size().height();
        let ts = tiny_skia::Transform::from_scale(sx, sy);
        resvg::render(&tree, ts, &mut pixmap.as_mut());

        let rgba = pixmap.take();
        let img = ico::IconImage::from_rgba_data(size, size, rgba);
        let entry = ico::IconDirEntry::encode(&img).expect("encode ico entry");
        icon_dir.add_entry(entry);
    }

    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR");
    let ico_path = format!("{out_dir}/linkglyph.ico");
    let mut f = std::fs::File::create(&ico_path).expect("create ico file");
    icon_dir.write(&mut f).expect("write ico");
    drop(f);

    // 3) 通过 winres 把图标写入 PE 资源
    let mut res = winres::WindowsResource::new();
    res.set_icon(&ico_path);
    res.compile().expect("winres compile");
}