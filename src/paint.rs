use crate::models::Article;
use eframe::egui::{self, *};
use std::collections::HashMap;

pub const BG: Color32 = Color32::from_rgb(12, 16, 26);
pub const SIDE: Color32 = Color32::from_rgb(18, 23, 36);
pub const CARD: Color32 = Color32::from_rgb(25, 32, 48);
pub const EDGE: Color32 = Color32::from_rgb(43, 53, 73);
pub const INK: Color32 = Color32::from_rgb(244, 246, 255);
pub const SUB: Color32 = Color32::from_rgb(158, 171, 197);
pub const FIRE: Color32 = Color32::from_rgb(255, 139, 78);
pub const AQUA: Color32 = Color32::from_rgb(88, 223, 218);
pub const HERO: &[u8] = include_bytes!("../assets/horizon.png");
const COVERS: &[u8] = include_bytes!("../assets/covers.png");

pub fn style(ctx: &Context) {
    ctx.set_theme(ThemePreference::Dark);
    let mut v = Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = SIDE;
    v.extreme_bg_color = BG;
    v.override_text_color = Some(INK);
    v.selection.bg_fill = Color32::from_rgb(146, 70, 48);
    v.hyperlink_color = FIRE;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, EDGE);
    v.widgets.inactive.weak_bg_fill = CARD;
    v.widgets.inactive.bg_fill = EDGE;
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(47, 57, 78);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, FIRE);
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, FIRE);
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
    ] {
        w.corner_radius = 9.into();
        w.expansion = 0.;
    }
    ctx.all_styles_mut(|s| {
        s.visuals = v.clone();
        s.spacing.item_spacing = vec2(9., 9.);
        s.spacing.button_padding = vec2(13., 8.);
        s.spacing.interact_size.y = 32.;
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(15.));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(14.));
        s.animation_time = 0.18;
    });
}

pub fn window_icon() -> IconData {
    let img = image::load_from_memory(HERO)
        .unwrap()
        .crop_imm(1035, 32, 267, 267)
        .resize_exact(96, 96, image::imageops::FilterType::Lanczos3)
        .into_rgba8();
    IconData {
        rgba: img.into_raw(),
        width: 96,
        height: 96,
    }
}

fn texture(ctx: &Context, name: &str, bytes: &[u8], mask: bool) -> TextureHandle {
    let mut img = image::load_from_memory(bytes).unwrap().into_rgba8();
    if mask {
        for pixel in img.pixels_mut() {
            pixel.0[..3].fill(255);
        }
    }
    let color =
        ColorImage::from_rgba_unmultiplied([img.width() as _, img.height() as _], img.as_raw());
    ctx.load_texture(name, color, TextureOptions::LINEAR)
}

pub struct Art {
    icons: HashMap<&'static str, TextureHandle>,
    banners: TextureHandle,
    covers: TextureHandle,
}

impl Art {
    pub fn new(ctx: &Context) -> Self {
        macro_rules! icons { ($($name:literal),+) => {
            [$(($name,texture(ctx,$name,include_bytes!(concat!("../assets/",$name,".png")),true))),+]
        }}
        let icons = icons!(
            "home", "layers", "projects", "discover", "search", "user", "refresh", "next",
            "spark-on", "saved", "saved-on", "list", "grid"
        )
        .into_iter()
        .collect();
        Self {
            icons,
            banners: texture(ctx, "horizon", HERO, false),
            covers: texture(ctx, "topics", COVERS, false),
        }
    }

    pub fn icon(&self, ui: &Ui, name: &str, pos: Pos2, size: f32, color: Color32) {
        let tex = &self.icons[name];
        let uv = if name == "next" && size < 0. {
            Rect {
                min: pos2(1., 0.),
                max: pos2(0., 1.),
            }
        } else {
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.))
        };
        ui.painter().image(
            tex.id(),
            Rect::from_center_size(pos, Vec2::splat(size.abs())),
            uv,
            color,
        );
    }

    pub fn mark(&self, ui: &Ui, rect: Rect) {
        Image::new(&self.banners)
            .uv(Rect::from_min_max(pos2(0.674, 0.031), pos2(0.848, 0.292)))
            .corner_radius(12)
            .paint_at(ui, rect);
    }

    pub fn tile(&self, ui: &Ui, rect: Rect, index: usize, hero: bool, zoom: f32, alpha: f32) {
        let tex = if hero { &self.banners } else { &self.covers };
        let cols = if hero { 1 } else { 3 };
        let tile = tex.size_vec2() / vec2(cols as f32, 3.);
        let origin = tile * vec2((index % cols) as f32, (index / cols) as f32);
        let area = tile - Vec2::splat(5.);
        let scale = (area.x / rect.width()).min(area.y / rect.height()) / zoom;
        let size = rect.size() * scale;
        let anchor = if hero {
            vec2(0.82, 0.47)
        } else {
            Vec2::splat(0.5)
        };
        let start = origin + Vec2::splat(2.5) + (area - size) * anchor;
        let uv = Rect::from_min_size((start / tex.size_vec2()).to_pos2(), size / tex.size_vec2());
        Image::new(tex)
            .uv(uv)
            .corner_radius(if hero { 18 } else { 11 })
            .tint(Color32::WHITE.gamma_multiply(alpha))
            .paint_at(ui, rect);
    }

    pub fn tool(&self, ui: &mut Ui, glyph: &str, hint: &str, active: bool) -> bool {
        let (r, res) = ui.allocate_exact_size(Vec2::splat(35.), Sense::click());
        let t = ui.ctx().animate_bool(res.id, res.hovered() || active);
        ui.painter().rect(
            r,
            10,
            CARD.lerp_to_gamma(Color32::from_rgb(67, 43, 40), t),
            Stroke::new(1.0_f32, EDGE.lerp_to_gamma(FIRE, t * 0.6)),
            StrokeKind::Inside,
        );
        self.icon(ui, glyph, r.center(), 18., SUB.lerp_to_gamma(FIRE, t));
        res.on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(hint)
            .clicked()
    }
}

pub fn label(ui: &Ui, pos: Pos2, text: &str, size: f32, color: Color32) {
    ui.painter().text(
        pos,
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(size),
        color,
    );
}

pub fn lines(ui: &Ui, rect: Rect, text: &str, size: f32, color: Color32, rows: usize) {
    let mut job =
        egui::text::LayoutJob::simple(text.into(), FontId::proportional(size), color, rect.width());
    job.wrap.max_rows = rows;
    job.wrap.break_anywhere = rows == 1;
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(rect.min, galley, color);
}

pub fn primary(text: &str) -> Button<'_> {
    Button::new(RichText::new(text).strong().color(BG))
        .fill(FIRE)
        .corner_radius(10)
}

pub fn topic(a: &Article, top: bool) -> (usize, &str, Color32) {
    if top {
        return (0, "置顶", FIRE);
    }
    let title = a.title.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| title.contains(w));
    let violet = Color32::from_rgb(196, 157, 255);
    let blue = Color32::from_rgb(112, 183, 255);
    if has(&["周刊", "周报", "日报"]) {
        (2, "技术周刊", AQUA)
    } else if has(&["kotlin", "协程"]) {
        (3, "Kotlin", violet)
    } else if has(&["flutter", "dart"]) {
        (5, "Flutter", blue)
    } else if has(&["架构", "mvvm", "compose", "viewmodel"]) {
        (1, "架构设计", blue)
    } else if has(&["ai ", "大模型", "agent", "gpt", "智能"]) {
        (6, "AI", FIRE)
    } else if has(&["音频", "视频", "播放器", "player"]) {
        (7, "音视频", violet)
    } else if has(&["studio", "插件", "桌面", "工具", "工具链"]) {
        ([8, 4, 1, 5][a.id.rem_euclid(4) as usize], "开发工具", AQUA)
    } else if has(&["鸿蒙", "harmonyos"]) {
        (5, "鸿蒙", blue)
    } else if has(&["android", "安卓"]) {
        (4, "Android", Color32::from_rgb(154, 222, 112))
    } else {
        let tag = match a.category.as_str() {
            "" | "自助" => "开发实践",
            v => v,
        };
        ([8, 0, 2, 1][a.id.rem_euclid(4) as usize], tag, FIRE)
    }
}

pub fn columns(width: f32, grid: bool) -> usize {
    if grid {
        ((width + 16.) / 290.).floor().clamp(1., 5.) as usize
    } else {
        1
    }
}

#[derive(Debug, PartialEq)]
pub enum Action {
    Preview,
    Open,
    Save,
}

impl Art {
    pub fn card(
        &self,
        ui: &mut Ui,
        rect: Rect,
        a: &Article,
        top: bool,
        grid: bool,
        saved: bool,
        cover: usize,
    ) -> Option<Action> {
        if !ui.is_rect_visible(rect) {
            return None;
        }
        let id = ui.make_persistent_id(("article", a.id, &a.link));
        let whole = ui
            .interact(rect, id, Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let mark = if grid {
            rect.right_top() + vec2(-34., 33.)
        } else {
            rect.right_center() - vec2(30., 0.)
        };
        let save = ui
            .interact(
                Rect::from_center_size(mark, Vec2::splat(34.)),
                id.with("bookmark"),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand);
        let t = ui.ctx().animate_bool(
            id.with("hover"),
            whole.hovered() || save.hovered() || whole.has_focus(),
        );
        let offset = vec2(0., -3. * t);
        let r = rect.translate(offset);
        let p = ui.painter();
        p.rect(
            r,
            16,
            CARD.lerp_to_gamma(Color32::from_rgb(33, 42, 62), t),
            Stroke::new(1.0_f32, EDGE.lerp_to_gamma(FIRE, t * 0.85)),
            StrokeKind::Inside,
        );
        let picture = if grid {
            Rect::from_min_size(
                r.min + vec2(10., 10.),
                vec2(r.width() - 20., r.height() - 119.),
            )
        } else {
            Rect::from_min_size(r.min + vec2(10., 10.), vec2(144., r.height() - 20.))
        };
        let (_, tag, color) = topic(a, top);
        self.tile(ui, picture, cover, false, 1. + t * 0.055, 1.);
        let pos = if grid {
            picture.left_bottom() + vec2(5., 9.)
        } else {
            picture.right_top() + vec2(17., 3.)
        };
        let width = r.right() - pos.x - if grid { 14. } else { 55. };
        lines(
            ui,
            Rect::from_min_size(pos, vec2(width, 50.)),
            &a.title,
            16.5,
            INK.lerp_to_gamma(FIRE, t * 0.8),
            2,
        );
        let y = r.bottom() - 27.;
        let tag = short(tag, if tag.is_ascii() { 10 } else { 6 });
        let tw = ui
            .painter()
            .layout_no_wrap(tag.clone(), FontId::proportional(12.), color)
            .size()
            .x
            + 15.;
        p.rect_filled(
            Rect::from_min_size(pos2(pos.x, y - 11.), vec2(tw, 22.)),
            6,
            color.gamma_multiply(0.14),
        );
        label(ui, pos2(pos.x + 7., y), &tag, 12., color);
        let date = a.date.split_whitespace().next().unwrap_or("");
        let dw = if date.is_empty() { 0. } else { 78. };
        lines(
            ui,
            Rect::from_min_size(
                pos2(pos.x + tw + 10., y - 9.),
                vec2((width - tw - dw - 16.).max(1.), 20.),
            ),
            &a.author,
            12.5,
            SUB,
            1,
        );
        if dw > 0. {
            p.text(
                pos2(pos.x + width, y),
                Align2::RIGHT_CENTER,
                short(date, 10),
                FontId::proportional(12.),
                SUB,
            );
        }
        if a.id > 0 {
            let center = mark + offset;
            p.circle_filled(
                center,
                15.,
                if save.hovered() {
                    FIRE
                } else {
                    Color32::from_black_alpha(168)
                },
            );
            self.icon(
                ui,
                if saved { "saved-on" } else { "saved" },
                center,
                17.,
                if save.hovered() {
                    BG
                } else if saved {
                    FIRE
                } else {
                    INK
                },
            );
            if save
                .on_hover_text(if saved {
                    "取消收藏"
                } else {
                    "收藏文章"
                })
                .clicked()
            {
                return Some(Action::Save);
            }
        }
        if whole.secondary_clicked() || whole.middle_clicked() {
            Some(Action::Open)
        } else if whole.clicked() {
            Some(Action::Preview)
        } else {
            None
        }
    }
}

pub fn short(text: &str, max: usize) -> String {
    let mut it = text.chars();
    let mut out: String = it.by_ref().take(max).collect();
    if it.next().is_some() {
        out.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn responsive_layout() {
        assert_eq!(columns(560., true), 1);
        assert_eq!(columns(594., true), 2);
        assert_eq!(columns(966., true), 3);
        assert_eq!(columns(1550., false), 1);
    }
    #[test]
    fn does_not_cut_utf8() {
        assert_eq!(short("架构指南", 2), "架构…");
        assert_eq!(short("Android", 10), "Android");
    }
}
