## 1. 空白 Tauri v2 + Rust 底座搭建
- [x] 1.1 创建纯空白静态前端承载页 `frontend/index.html`（零功能、零按钮、零说明性文本）与工程 `package.json`。
- [x] 1.2 创建 `src-tauri/` Tauri v2 Rust 宿主工程（`Cargo.toml`、`build.rs`、`tauri.conf.json`、`src/main.rs`、`src/lib.rs`、`icons/`）。
- [x] 1.3 执行零警告编译检查（`cargo check` / `cargo clippy`）与 Tauri Release 构建，生成独立 Windows `.exe`。
- [-] 1.4 实测校验：已确认 `frontend/index.html` 无功能控件与说明文本、`.exe` 成功生成且原生 HWND 创建正常；因命令沙箱处于隔离桌面 `exebox-*`，WebView2 控制器在普通交互桌面 `WinSta0\Default` 的双击亮屏待用户实测确认后归档。
