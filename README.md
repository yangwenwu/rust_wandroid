# Rust 玩 Android

使用 Rust 和 eframe / egui 实现的桌面客户端。文章、项目和知识体系数据来自 [玩 Android 开放 API](https://www.wanandroid.com/blog/show/2)。

![首页实机截图](home.png)

## 功能

- 首页推荐每 6 秒自动切换，悬停暂停，也可手动翻页并点击标题打开原文。
- 按知识体系和项目分类浏览，或使用网站导航和关键词搜索。
- 在系统浏览器中打开文章原文。
- 使用玩 Android 账号登录或注册，在「我的」查看收藏和个人分享。

## 运行

在装有 Rust 和 Cargo 的 Windows 环境中执行以下命令。首次构建需要下载依赖，应用加载文章和使用账号功能时需要联网。

```powershell
git clone https://github.com/yangwenwu/rust_wandroid.git
Set-Location rust_wandroid
cargo run --locked
```

如需构建发布版本，运行 `cargo build --release --locked`，可执行文件位于 `target/release/rust_wandroid.exe`。

## 源码结构

| 文件 | 职责 |
| --- | --- |
| [src/main.rs](src/main.rs) | 配置并启动桌面窗口 |
| [src/app.rs](src/app.rs) | 页面渲染、交互状态和后台请求调度 |
| [src/api.rs](src/api.rs) | HTTP 请求、账号和收藏接口 |
| [src/models.rs](src/models.rs) | 文章、分类、分页和错误类型 |

运行 `cargo test --locked` 可编译测试目标。当前项目尚未添加自动化测试用例。
