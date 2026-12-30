# WanAndroid · Rust 桌面客户端

使用 Rust、eframe 和 egui 开发。文章和推荐数据来自[玩 Android 开放 API](https://www.wanandroid.com/blog/show/2)。

[下载 Windows x64 客户端](https://github.com/yangwenwu/rust_wandroid/raw/refs/heads/main/dist/rust_wandroid.exe)，保存后双击运行，无需安装 Rust。

![推荐轮播与文章卡片](docs/home.png)

## 阅读与操作

- 首页提供推荐轮播、置顶与最新文章。鼠标移到轮播图上可暂停，点击圆点或箭头切换推荐。
- 知识体系、开源项目与网站导航支持分类筛选。卡片和列表可随时切换。左侧快捷搜索可以直接查找 Kotlin、Compose、Flutter 或 AI。
- 单击文章打开预览，按 Esc 或点击背景关闭。右键或中键可直接打开原文。预览提供复制链接、收藏和两种打开方式。
- 默认使用系统浏览器。Windows 版可在左下角选「应用内打开」。内置阅读依赖 [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)，可前进、后退、刷新或返回应用。网页和客户端各自管理登录状态。
- 按 Ctrl+K 聚焦搜索，按 F5 刷新。登录后可通过书签按钮收藏文章，在「我的」管理收藏和查看分享。

![文章预览](docs/preview.png)

## 热门搜索

点击插画卡片即可搜索，结果页可通过上方词条切换关键词。使用 "rust_wandroid.exe --search" 可直接进入搜索页。

![热门搜索卡片](docs/search.png)

## 本地数据

Windows 版在 `%LOCALAPPDATA%\WanAndroidRust` 存放视图偏好与首页缓存。未登录时成功获取的公开首页用于下次启动和网络异常时显示。缓存不包含收藏标记、密码或客户端登录 Cookie。内嵌网页使用独立的 Browser 目录。

## Windows 运行与构建

使用 Rust 稳定版及 Windows MSVC 编译工具链，在项目目录运行以下 PowerShell 命令。

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\rust_wandroid.exe
```

插画和图标嵌入可执行文件。复制 `target\release\rust_wandroid.exe` 即可在已安装 WebView2 Runtime 的 Windows x64 电脑使用内嵌阅读。

## 源码

| 文件 | 职责 |
| --- | --- |
| [main.rs](src/main.rs) | 桌面窗口和图标 |
| [app.rs](src/app.rs) | 账号、缓存、分页与后台任务 |
| [screens.rs](src/app/screens.rs) | 导航、推荐、分类、搜索、文章预览 |
| [paint.rs](src/paint.rs) | 配色、插画和自适应卡片 |
| [browser.rs](src/browser.rs) | 网页地址校验和内嵌浏览器 |
| [api.rs](src/api.rs) | 玩 Android API 与内容解析 |
| [models.rs](src/models.rs) | 文章、分类、分页和错误类型 |

推荐插画和主题封面由 imagegen 生成。线框图标沿用 C++ 版，见 [Lucide 许可](assets/LUCIDE-LICENSE.txt)。
