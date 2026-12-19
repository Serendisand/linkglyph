# LinkGlyph

> 轻量 Windows 快捷方式 (.lnk) 图标替换工具 —— 选文件、选图片、一键生效。

**LinkGlyph** = **Link**（快捷方式）+ **Glyph**（图标）。只做一件事：把任意 `.lnk` 的图标换成你指定的图片，自动处理格式转换。原生界面、双语支持、产物仅数 MB。

---

## 特性

- 原生文件选择框：选择 `.lnk` 与图标图片，无需手输路径
- 自动定位与判断：读取目标路径与现有图标字段，自动写回
- 格式自动转换：`ICO / PNG / JPG / JPEG / BMP / GIF / WEBP / TIFF` → 多尺寸 ICO（16/24/32/48/64/256）
- 严格校验：解码或转换失败则清空图标并禁止应用
- 原生 i18n：简体中文 / English 实时切换
- 极简占用：FLTK 静态链接 + LTO + strip，exe 数 MB，内存低
- 矢量图标：`assets/linkglyph.svg` 编译期渲染多尺寸 ICO 并嵌入 PE 资源

---

## 下载

前往 [Releases](../../releases) 下载最新的 `LinkGlyph.exe`（Windows x64）。

> 所有发布均为 **pre-release**。双击运行，无需安装。

---

## 使用

1. 点击 **选择快捷方式 (.lnk)** → 选择要修改的快捷方式（界面显示目标路径）
2. 点击 **选择图标文件** → 选择图片（ICO 直接使用，其他格式自动转多尺寸 ICO；失败则禁止应用）
3. 点击 **应用图标** → 图标写回 `.lnk`
4. 右上角按钮切换 **English / 中文**

> 提示：资源管理器可能缓存旧图标，可刷新桌面或重启资源管理器。

---

## 从源码构建

**环境**：Rust stable + `x86_64-pc-windows-msvc` + VS Build Tools（提供 `rc.exe`）

```bash
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

产物：`target/x86_64-pc-windows-msvc/release/LinkGlyph.exe`

---

## GitHub Actions 构建

1. **Actions** → **Build LinkGlyph (Windows x64)** → **Run workflow**
2. 在 `tag` 输入框填入目标 tag（如 `v0.4.0`）
3. 工作流自动：检出该 tag → 构建 exe → 创建 **pre-release** 并上传资产

---

## 项目结构

```
linkglyph/
├── Cargo.toml
├── build.rs                     # SVG → 多尺寸 ICO → PE 资源
├── assets/linkglyph.svg         # 唯一矢量图标源
├── src/
│   ├── main.rs                  # FLTK 界面与事件
│   ├── i18n.rs                  # 简中 / English 文案表
│   ├── shortcut.rs              # .lnk 读写（mslnk）
│   └── icon.rs                  # 图片 → 多尺寸 ICO
└── .github/workflows/build.yml  # 手动输入 tag，构建并发布 pre-release
```

---

## 版本历史

| 版本 | 主题 | 关键变化 |
|---|---|---|
| v0.1.0 | 基础可用 | 文件选择框、`.lnk` 读写、格式转换、i18n |
| v0.2.0 | 健壮性 | 转换失败禁止应用、目标回显、错误本地化 |
| v0.3.0 | 品牌化 | 更名 LinkGlyph；矢量图标；嵌入 PE 资源 |
| v0.4.0 | 体验打磨 | 产物名统一；工作流支持手动 tag + pre-release |

---

## 常见问题

**Q：应用图标后资源管理器没立即变化？** Windows 有 `.lnk` 图标缓存，可刷新桌面、重启资源管理器或重新登录。

**Q：支持哪些格式？** `ICO / PNG / JPG / JPEG / BMP / GIF / WEBP / TIFF`，非 ICO 自动转多尺寸 ICO。

**Q：转换失败会怎样？** 清空已选图标并禁止应用，避免写入无效资源。

**Q：为什么都是 pre-release？** 持续迭代阶段，便于快速验证与回退。

---

## 许可证

[MIT](LICENSE)
