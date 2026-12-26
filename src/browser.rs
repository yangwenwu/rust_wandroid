use std::path::PathBuf;
use url::Url;

pub fn safe(link: &str) -> bool {
    Url::parse(link).is_ok_and(|url| {
        matches!(url.scheme(), "http" | "https")
            && url.host().is_some()
            && url.username().is_empty()
            && url.password().is_none()
    })
}

pub fn directory() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("WanAndroidRust");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

#[cfg(windows)]
pub struct Reader {
    view: wry::WebView,
    _context: wry::WebContext,
    links: std::sync::mpsc::Receiver<String>,
    size: [u32; 3],
    address: String,
}

#[cfg(windows)]
impl Reader {
    pub fn new(
        ctx: &eframe::egui::Context,
        frame: &eframe::Frame,
        link: &str,
    ) -> wry::Result<Self> {
        let mut context = wry::WebContext::new(directory().map(|d| d.join("Browser")));
        let (tx, links) = std::sync::mpsc::channel();
        let notify = ctx.clone();
        let redraw = ctx.clone();
        let size = Self::size(ctx);
        let view = wry::WebViewBuilder::new_with_web_context(&mut context)
            .with_bounds(Self::bounds(size))
            .with_navigation_handler(|url| safe(&url))
            .with_new_window_req_handler(move |url, _| {
                if safe(&url) {
                    let _ = tx.send(url);
                    notify.request_repaint();
                }
                wry::NewWindowResponse::Deny
            })
            .with_on_page_load_handler(move |_, _| redraw.request_repaint())
            .with_url(link)
            .build_as_child(frame)?;
        Ok(Self {
            view,
            _context: context,
            links,
            size,
            address: link.to_owned(),
        })
    }
    fn size(ctx: &eframe::egui::Context) -> [u32; 3] {
        let p = ctx.pixels_per_point();
        let area = ctx.screen_rect();
        [
            (p * area.width()).round() as _,
            (p * (area.height() - 62.).max(1.)).round() as _,
            (p * 62.).round() as _,
        ]
    }
    fn bounds([w, h, y]: [u32; 3]) -> wry::Rect {
        wry::Rect {
            position: wry::dpi::PhysicalPosition::new(0, y as i32).into(),
            size: wry::dpi::PhysicalSize::new(w, h).into(),
        }
    }
    pub fn render(&mut self, ctx: &eframe::egui::Context) -> bool {
        use eframe::egui::*;
        let size = Self::size(ctx);
        if self.size != size {
            let _ = self.view.set_bounds(Self::bounds(size));
            self.size = size;
        }
        while let Ok(url) = self.links.try_recv() {
            let _ = self.view.load_url(&url);
        }
        if let Ok(url) = self.view.url() {
            if safe(&url) {
                self.address = url;
            }
        }
        let mut close = false;
        CentralPanel::default()
            .frame(Frame::new().inner_margin(13).fill(crate::paint::SIDE))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    close = ui.add(crate::paint::primary("返回应用")).clicked();
                    if ui.button("后退").clicked() {
                        let _ = self.view.evaluate_script("history.back()");
                    }
                    if ui.button("前进").clicked() {
                        let _ = self.view.evaluate_script("history.forward()");
                    }
                    if ui.button("刷新").clicked() {
                        let _ = self.view.reload();
                    }
                    ui.add_sized(
                        [ui.available_width() - 146., 34.],
                        TextEdit::singleline(&mut self.address.as_str()).clip_text(true),
                    );
                    if ui.button("系统浏览器打开").clicked() && safe(&self.address) {
                        let _ = open::that(&self.address);
                    }
                });
            });
        close
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_links_only() {
        assert!(safe("https://www.wanandroid.com/index"));
        for link in [
            "file:///C:/a",
            "javascript:void(0)",
            "https://",
            "https://name@site.com",
        ] {
            assert!(!safe(link));
        }
    }
}
