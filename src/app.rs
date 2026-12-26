use crate::api::WanClient;
use crate::models::{ApiError, Article, Banner, Category, NavigationGroup, Page, Profile};
use eframe::egui;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Home,
    Tree,
    Projects,
    Navigation,
    Search,
    Mine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MineSubTab {
    Favorites,
    Shares,
}

#[derive(Debug)]
enum Msg {
    HomeLoaded {
        reset: bool,
        banners: Vec<Banner>,
        top: Vec<Article>,
        page: Result<Page, ApiError>,
    },
    TreeLoaded(Result<Vec<Category>, ApiError>),
    TreeArticlesLoaded {
        cid: i64,
        reset: bool,
        page: Result<Page, ApiError>,
    },
    ProjectsLoaded(Result<Vec<Category>, ApiError>),
    ProjectArticlesLoaded {
        cid: Option<i64>,
        reset: bool,
        page: Result<Page, ApiError>,
    },
    NavigationLoaded(Result<Vec<NavigationGroup>, ApiError>),
    HotKeysLoaded(Result<Vec<String>, ApiError>),
    SearchLoaded {
        reset: bool,
        page: Result<Page, ApiError>,
    },
    AuthResult(Result<Profile, ApiError>),
    LoggedOut,
    FavoritesLoaded {
        reset: bool,
        page: Result<Page, ApiError>,
    },
    SharesLoaded {
        reset: bool,
        page: Result<Page, ApiError>,
    },
    CollectToggled {
        target_id: i64,
        new_collected: bool,
        res: Result<(), ApiError>,
    },
}

pub struct WanApp {
    client: WanClient,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,

    tab: Tab,
    loading: bool,
    status: String,
    is_error: bool,

    // Home
    banners: Vec<Banner>,
    top_articles: Vec<Article>,
    home_articles: Vec<Article>,
    home_page: usize,
    home_over: bool,

    // Tree
    tree: Vec<Category>,
    selected_tree_id: Option<i64>,
    selected_tree_name: String,
    tree_articles: Vec<Article>,
    tree_page: usize,
    tree_over: bool,

    // Projects
    projects: Vec<Category>,
    selected_project_id: Option<i64>, // None => latest projects
    selected_project_name: String,
    project_articles: Vec<Article>,
    project_page: usize,
    project_over: bool,

    // Navigation
    navigation: Vec<NavigationGroup>,

    // Search
    search_query: String,
    hot_keys: Vec<String>,
    search_articles: Vec<Article>,
    search_page: usize,
    search_over: bool,

    // Mine / Auth
    profile: Option<Profile>,
    username: String,
    password: String,
    repassword: String,
    is_register_mode: bool,
    mine_sub_tab: MineSubTab,
    favorites: Vec<Article>,
    favorites_page: usize,
    favorites_over: bool,
    shares: Vec<Article>,
    shares_page: usize,
    shares_over: bool,
}

impl WanApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_chinese_fonts(&cc.egui_ctx);
        let rgb = egui::Color32::from_rgb;
        let mut v = egui::Visuals::dark();
        v.panel_fill = rgb(10, 16, 32);
        v.widgets.inactive.weak_bg_fill = rgb(34, 52, 83);
        v.widgets.inactive.fg_stroke.color = rgb(192, 210, 238);
        v.widgets.hovered.weak_bg_fill = rgb(42, 75, 110);
        v.selection.bg_fill = rgb(28, 94, 113);
        v.hyperlink_color = rgb(217, 235, 255);
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        cc.egui_ctx.set_visuals(v);
        cc.egui_ctx.style_mut(|s| {
            s.spacing.button_padding = egui::vec2(12., 6.);
            s.spacing.item_spacing = egui::vec2(9., 6.);
            s.spacing.window_margin = egui::Margin::symmetric(18, 10);
        });

        let (tx, rx) = channel();
        let mut app = Self {
            client: WanClient::new(),
            tx,
            rx,
            tab: Tab::Home,
            loading: false,
            status: "就绪".to_string(),
            is_error: false,

            banners: Vec::new(),
            top_articles: Vec::new(),
            home_articles: Vec::new(),
            home_page: 0,
            home_over: true,

            tree: Vec::new(),
            selected_tree_id: None,
            selected_tree_name: String::new(),
            tree_articles: Vec::new(),
            tree_page: 0,
            tree_over: true,

            projects: Vec::new(),
            selected_project_id: None,
            selected_project_name: "最新项目".to_string(),
            project_articles: Vec::new(),
            project_page: 0,
            project_over: true,

            navigation: Vec::new(),

            search_query: String::new(),
            hot_keys: Vec::new(),
            search_articles: Vec::new(),
            search_page: 0,
            search_over: true,

            profile: None,
            username: String::new(),
            password: String::new(),
            repassword: String::new(),
            is_register_mode: false,
            mine_sub_tab: MineSubTab::Favorites,
            favorites: Vec::new(),
            favorites_page: 0,
            favorites_over: true,
            shares: Vec::new(),
            shares_page: 1,
            shares_over: true,
        };

        app.load_home(true, &cc.egui_ctx);
        app
    }

    fn set_status(&mut self, msg: impl Into<String>, is_error: bool) {
        self.status = msg.into();
        self.is_error = is_error;
    }

    fn handle_error(&mut self, err: ApiError) {
        if err.is_auth_expired() {
            self.profile = None;
            self.favorites.clear();
            self.shares.clear();
            self.set_status("登录已过期，请重新登录", true);
        } else {
            self.set_status(err.message, true);
        }
    }

    fn load_home(&mut self, reset: bool, ctx: &egui::Context) {
        self.loading = true;
        self.set_status("正在加载首页…", false);
        let page = if reset { 0 } else { self.home_page + 1 };
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();

        thread::spawn(move || {
            let banners = if reset {
                client.banners().unwrap_or_default()
            } else {
                Vec::new()
            };
            let top = if reset {
                client.top().unwrap_or_default()
            } else {
                Vec::new()
            };
            let res = client.home(page);
            let _ = tx.send(Msg::HomeLoaded {
                reset,
                banners,
                top,
                page: res,
            });
            ctx.request_repaint();
        });
    }

    fn load_tree(&mut self, ctx: &egui::Context) {
        self.loading = true;
        self.set_status("正在加载体系分类…", false);
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(Msg::TreeLoaded(client.tree()));
            ctx.request_repaint();
        });
    }

    fn load_tree_articles(&mut self, cid: i64, reset: bool, ctx: &egui::Context) {
        self.loading = true;
        self.set_status("正在加载分类文章…", false);
        let page = if reset { 0 } else { self.tree_page + 1 };
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(Msg::TreeArticlesLoaded {
                cid,
                reset,
                page: client.category_articles(cid, page),
            });
            ctx.request_repaint();
        });
    }

    fn load_projects(&mut self, ctx: &egui::Context) {
        self.loading = true;
        self.set_status("正在加载项目分类…", false);
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(Msg::ProjectsLoaded(client.projects()));
            ctx.request_repaint();
        });
    }

    fn load_project_articles(&mut self, cid: Option<i64>, reset: bool, ctx: &egui::Context) {
        self.loading = true;
        self.set_status("正在加载项目列表…", false);
        let page = match (cid, reset) {
            (Some(_), true) => 1,
            (None, true) => 0,
            (_, false) => self.project_page + 1,
        };
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let res = match cid {
                Some(id) => client.project_articles(id, page),
                None => client.latest_projects(page),
            };
            let _ = tx.send(Msg::ProjectArticlesLoaded {
                cid,
                reset,
                page: res,
            });
            ctx.request_repaint();
        });
    }

    fn load_navigation(&mut self, ctx: &egui::Context) {
        self.loading = true;
        self.set_status("正在加载导航…", false);
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(Msg::NavigationLoaded(client.navigation()));
            ctx.request_repaint();
        });
    }

    fn load_hot_keys(&mut self, ctx: &egui::Context) {
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(Msg::HotKeysLoaded(client.hot_keys()));
            ctx.request_repaint();
        });
    }

    fn load_search(&mut self, reset: bool, ctx: &egui::Context) {
        let query = self.search_query.trim().to_string();
        if query.is_empty() {
            self.set_status("请输入搜索关键词", true);
            return;
        }
        self.loading = true;
        self.set_status(format!("正在搜索：{query}…"), false);
        let page = if reset { 0 } else { self.search_page + 1 };
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(Msg::SearchLoaded {
                reset,
                page: client.search(&query, page),
            });
            ctx.request_repaint();
        });
    }

    fn submit_auth(&mut self, ctx: &egui::Context) {
        let user = self.username.trim().to_string();
        let pass = self.password.clone();
        let repass = self.repassword.clone();
        if user.is_empty() || pass.is_empty() {
            self.set_status("用户名和密码不能为空", true);
            return;
        }
        if self.is_register_mode && pass != repass {
            self.set_status("两次输入的密码不一致", true);
            return;
        }

        self.loading = true;
        let is_reg = self.is_register_mode;
        self.set_status(
            if is_reg {
                "正在注册…"
            } else {
                "正在登录…"
            },
            false,
        );
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let res = (|| {
                if is_reg {
                    client.register(&user, &pass, &repass)?;
                }
                client.login(&user, &pass)?;
                client.profile()
            })();
            let _ = tx.send(Msg::AuthResult(res));
            ctx.request_repaint();
        });
    }

    fn logout(&mut self, ctx: &egui::Context) {
        self.loading = true;
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = client.logout();
            let _ = tx.send(Msg::LoggedOut);
            ctx.request_repaint();
        });
    }

    fn load_favorites(&mut self, reset: bool, ctx: &egui::Context) {
        self.loading = true;
        self.set_status("正在加载收藏…", false);
        let page = if reset { 0 } else { self.favorites_page + 1 };
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(Msg::FavoritesLoaded {
                reset,
                page: client.favorites(page),
            });
            ctx.request_repaint();
        });
    }

    fn load_shares(&mut self, reset: bool, ctx: &egui::Context) {
        self.loading = true;
        self.set_status("正在加载分享…", false);
        let page = if reset { 1 } else { self.shares_page + 1 };
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(Msg::SharesLoaded {
                reset,
                page: client.shares(page),
            });
            ctx.request_repaint();
        });
    }

    fn toggle_collect(&mut self, article: &Article, in_favorites: bool, ctx: &egui::Context) {
        if self.profile.is_none() {
            self.set_status("请先在「我的」页面登录", true);
            return;
        }
        let id = article.id;
        let target_id = article.target_id();
        let new_collected = if in_favorites {
            false
        } else {
            !article.collected
        };
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let res = if in_favorites {
                client.remove_favorite(id, target_id)
            } else if new_collected {
                client.collect(target_id)
            } else {
                client.uncollect(target_id)
            };
            let _ = tx.send(Msg::CollectToggled {
                target_id,
                new_collected,
                res,
            });
            ctx.request_repaint();
        });
    }

    fn drain_messages(&mut self, ctx: &egui::Context) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::HomeLoaded {
                    reset,
                    banners,
                    top,
                    page,
                } => {
                    self.loading = false;
                    if reset {
                        self.banners = banners;
                        self.top_articles = top;
                    }
                    match page {
                        Ok(p) => {
                            if reset {
                                self.home_articles = p.articles;
                                self.home_page = 0;
                            } else {
                                self.home_articles.extend(p.articles);
                                self.home_page += 1;
                            }
                            self.home_over = p.over;
                            self.set_status(
                                format!("首页已加载（{} 篇）", self.home_articles.len()),
                                false,
                            );
                        }
                        Err(e) => self.handle_error(e),
                    }
                }
                Msg::TreeLoaded(res) => {
                    self.loading = false;
                    match res {
                        Ok(list) => {
                            self.tree = list;
                            self.set_status(
                                format!("已加载 {} 个体系分类", self.tree.len()),
                                false,
                            );
                        }
                        Err(e) => self.handle_error(e),
                    }
                }
                Msg::TreeArticlesLoaded { cid, reset, page } => {
                    self.loading = false;
                    if self.selected_tree_id != Some(cid) {
                        continue;
                    }
                    match page {
                        Ok(p) => {
                            if reset {
                                self.tree_articles = p.articles;
                                self.tree_page = 0;
                            } else {
                                self.tree_articles.extend(p.articles);
                                self.tree_page += 1;
                            }
                            self.tree_over = p.over;
                            self.set_status(
                                format!(
                                    "{}（{} 篇）",
                                    self.selected_tree_name,
                                    self.tree_articles.len()
                                ),
                                false,
                            );
                        }
                        Err(e) => self.handle_error(e),
                    }
                }
                Msg::ProjectsLoaded(res) => {
                    self.loading = false;
                    match res {
                        Ok(list) => {
                            self.projects = list;
                            self.set_status(
                                format!("已加载 {} 个项目分类", self.projects.len()),
                                false,
                            );
                        }
                        Err(e) => self.handle_error(e),
                    }
                }
                Msg::ProjectArticlesLoaded { cid, reset, page } => {
                    self.loading = false;
                    if self.selected_project_id != cid {
                        continue;
                    }
                    match page {
                        Ok(p) => {
                            if reset {
                                self.project_articles = p.articles;
                                self.project_page = if cid.is_some() { 1 } else { 0 };
                            } else {
                                self.project_articles.extend(p.articles);
                                self.project_page += 1;
                            }
                            self.project_over = p.over;
                            self.set_status(
                                format!(
                                    "{}（{} 篇）",
                                    self.selected_project_name,
                                    self.project_articles.len()
                                ),
                                false,
                            );
                        }
                        Err(e) => self.handle_error(e),
                    }
                }
                Msg::NavigationLoaded(res) => {
                    self.loading = false;
                    match res {
                        Ok(list) => {
                            self.navigation = list;
                            self.set_status(
                                format!("已加载 {} 个导航分组", self.navigation.len()),
                                false,
                            );
                        }
                        Err(e) => self.handle_error(e),
                    }
                }
                Msg::HotKeysLoaded(res) => {
                    if let Ok(keys) = res {
                        self.hot_keys = keys;
                    }
                }
                Msg::SearchLoaded { reset, page } => {
                    self.loading = false;
                    match page {
                        Ok(p) => {
                            if reset {
                                self.search_articles = p.articles;
                                self.search_page = 0;
                            } else {
                                self.search_articles.extend(p.articles);
                                self.search_page += 1;
                            }
                            self.search_over = p.over;
                            self.set_status(
                                format!("搜索结果：{} 篇", self.search_articles.len()),
                                false,
                            );
                        }
                        Err(e) => self.handle_error(e),
                    }
                }
                Msg::AuthResult(res) => {
                    self.loading = false;
                    match res {
                        Ok(profile) => {
                            let name = profile.name.clone();
                            self.profile = Some(profile);
                            self.password.clear();
                            self.repassword.clear();
                            self.set_status(format!("欢迎回来，{name}"), false);
                            self.load_favorites(true, ctx);
                        }
                        Err(e) => self.handle_error(e),
                    }
                }
                Msg::LoggedOut => {
                    self.loading = false;
                    self.profile = None;
                    self.favorites.clear();
                    self.shares.clear();
                    self.set_status("已退出登录", false);
                }
                Msg::FavoritesLoaded { reset, page } => {
                    self.loading = false;
                    match page {
                        Ok(p) => {
                            if reset {
                                self.favorites = p.articles;
                                self.favorites_page = 0;
                            } else {
                                self.favorites.extend(p.articles);
                                self.favorites_page += 1;
                            }
                            self.favorites_over = p.over;
                            self.set_status(
                                format!("我的收藏：{} 篇", self.favorites.len()),
                                false,
                            );
                        }
                        Err(e) => self.handle_error(e),
                    }
                }
                Msg::SharesLoaded { reset, page } => {
                    self.loading = false;
                    match page {
                        Ok(p) => {
                            if reset {
                                self.shares = p.articles;
                                self.shares_page = 1;
                            } else {
                                self.shares.extend(p.articles);
                                self.shares_page += 1;
                            }
                            self.shares_over = p.over;
                            self.set_status(format!("我的分享：{} 篇", self.shares.len()), false);
                        }
                        Err(e) => self.handle_error(e),
                    }
                }
                Msg::CollectToggled {
                    target_id,
                    new_collected,
                    res,
                } => match res {
                    Ok(()) => {
                        for list in [
                            &mut self.top_articles,
                            &mut self.home_articles,
                            &mut self.tree_articles,
                            &mut self.project_articles,
                            &mut self.search_articles,
                            &mut self.shares,
                        ] {
                            for a in list.iter_mut() {
                                if a.target_id() == target_id {
                                    a.collected = new_collected;
                                }
                            }
                        }
                        if !new_collected {
                            self.favorites.retain(|a| a.target_id() != target_id);
                        }
                        self.set_status(
                            if new_collected {
                                "已收藏"
                            } else {
                                "已取消收藏"
                            },
                            false,
                        );
                    }
                    Err(e) => self.handle_error(e),
                },
            }
        }
    }

    fn render_article_list(
        &mut self,
        ui: &mut egui::Ui,
        articles: &[Article],
        badge: Option<&str>,
        in_favorites: bool,
        ctx: &egui::Context,
    ) {
        let mut to_toggle: Option<Article> = None;
        for a in articles {
            egui::Frame::new()
                .fill(egui::Color32::from_rgb(20, 31, 54))
                .corner_radius(12)
                .inner_margin(14)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        if let Some(b) = badge {
                            ui.colored_label(
                                egui::Color32::from_rgb(255, 174, 106),
                                format!("[{b}]"),
                            );
                        }
                        let title_resp = ui.link(egui::RichText::new(&a.title).strong().size(17.0));
                        if title_resp.clicked() && is_safe_url(&a.link) {
                            let _ = open::that(&a.link);
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "作者：{}   分类：{}   {}",
                                a.author, a.category, a.date
                            ))
                            .small()
                            .color(egui::Color32::from_rgb(160, 179, 207)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let btn_text = if in_favorites || a.collected {
                                "取消收藏"
                            } else {
                                "收藏"
                            };
                            if ui.small_button(btn_text).clicked() {
                                to_toggle = Some(a.clone());
                            }
                        });
                    });
                });
            ui.add_space(4.0);
        }
        if let Some(a) = to_toggle {
            self.toggle_collect(&a, in_favorites, ctx);
        }
    }

    fn show_home(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.heading("今日阅读");
            if ui.button("刷新").clicked() {
                self.load_home(true, ctx);
            }
        });
        ui.separator();

        let banners = self.banners.clone();
        let top = self.top_articles.clone();
        let home = self.home_articles.clone();
        let over = self.home_over;
        let loading = self.loading;

        egui::ScrollArea::vertical().show(ui, |ui| {
            use egui::{vec2, Color32, RichText, Stroke};
            let mint = Color32::from_rgb(85, 236, 210);
            let id = ui.id().with("featured");
            let now = ctx.input(|i| i.time);
            let (mut index, mut since) = ctx
                .data_mut(|d| d.get_temp::<(usize, f64)>(id))
                .unwrap_or((0, now));
            let count = banners.len().max(1);
            index %= count;
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 156.), egui::Sense::hover());
            let p = ui.painter_at(rect);
            p.rect_filled(rect, 16, Color32::from_rgb(30, 42, 88));
            let center = rect.right_center() - vec2(127., 0.);
            for i in 0..24 {
                let t = i as f32;
                let c = Color32::from_rgb(98, 95 + i * 6, 238);
                p.circle_stroke(
                    center + vec2(t * 4. - 46., (t * 0.21).sin() * 21.),
                    61. + t * 1.8,
                    Stroke::new(1.3_f32, c),
                );
            }
            p.circle_filled(center, 24., mint);
            let origin = rect.min + vec2(24., 18.);
            p.text(
                origin,
                egui::Align2::LEFT_TOP,
                "精选推荐    /    SPOTLIGHT",
                egui::FontId::proportional(14.),
                mint,
            );
            let width = rect.width() - 330.;
            let mut featured = ui.new_child(egui::UiBuilder::new().max_rect(
                egui::Rect::from_min_size(origin + vec2(0., 32.), vec2(width, 90.)),
            ));
            {
                let ui = &mut featured;
                if let Some(b) = banners.get(index) {
                    let link = ui
                        .add(
                            egui::Label::new(
                                RichText::new(&b.title).size(23.).color(Color32::WHITE),
                            )
                            .truncate()
                            .sense(egui::Sense::click()),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(&b.title);
                    if link.clicked() && is_safe_url(&b.url) {
                        let _ = open::that(&b.url);
                    }
                    ui.add_space(7.);
                    ui.horizontal(|ui| {
                        if ui.button("上一条").clicked() {
                            index = (index + count - 1) % count;
                            since = now;
                        }
                        ui.colored_label(mint, format!("{:02}  /  {:02}", index + 1, count));
                        if ui.button("下一条").clicked() {
                            index = (index + 1) % count;
                            since = now;
                        }
                    });
                } else {
                    ui.label(RichText::new("玩安卓开发者社区").size(24.));
                    ui.label("探索 Android 技术文章与开源项目");
                }
            }

            if count > 1 {
                if ui.rect_contains_pointer(rect) {
                    since = now;
                }
                if now - since >= 6. {
                    index = (index + 1) % count;
                    since = now;
                    ctx.request_repaint();
                }
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                    (6. + since - now).max(0.),
                ));
            }
            ctx.data_mut(|d| d.insert_temp(id, (index, since)));
            ui.add_space(6.);
            ui.label(RichText::new("文章动态").size(18.).strong());

            if !top.is_empty() {
                self.render_article_list(ui, &top, Some("置顶"), false, ctx);
            }
            self.render_article_list(ui, &home, None, false, ctx);

            if !home.is_empty() && !over {
                ui.add_space(6.0);
                if ui
                    .add_enabled(!loading, egui::Button::new("加载更多"))
                    .clicked()
                {
                    self.load_home(false, ctx);
                }
            }
        });
    }

    fn show_tree(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.heading("知识体系");
            if ui.button("刷新分类").clicked() {
                self.load_tree(ctx);
            }
        });
        ui.separator();

        let tree = self.tree.clone();
        let mut pick: Option<(i64, String)> = None;

        ui.columns(2, |cols| {
            egui::ScrollArea::vertical()
                .id_salt("tree_left")
                .show(&mut cols[0], |ui| {
                    for parent in &tree {
                        ui.label(egui::RichText::new(&parent.name).strong());
                        ui.horizontal_wrapped(|ui| {
                            for child in &parent.children {
                                let selected = self.selected_tree_id == Some(child.id);
                                if ui.selectable_label(selected, &child.name).clicked() {
                                    pick = Some((child.id, child.name.clone()));
                                }
                            }
                        });
                        ui.add_space(6.0);
                    }
                });

            egui::ScrollArea::vertical()
                .id_salt("tree_right")
                .show(&mut cols[1], |ui| {
                    if let Some(cid) = self.selected_tree_id {
                        ui.label(
                            egui::RichText::new(&self.selected_tree_name)
                                .strong()
                                .size(16.0),
                        );
                        ui.add_space(4.0);
                        let articles = self.tree_articles.clone();
                        self.render_article_list(ui, &articles, None, false, ctx);
                        if !articles.is_empty() && !self.tree_over {
                            if ui
                                .add_enabled(!self.loading, egui::Button::new("加载更多"))
                                .clicked()
                            {
                                self.load_tree_articles(cid, false, ctx);
                            }
                        }
                    } else {
                        ui.label("请从左侧选择一个二级分类");
                    }
                });
        });

        if let Some((cid, name)) = pick {
            self.selected_tree_id = Some(cid);
            self.selected_tree_name = name;
            self.load_tree_articles(cid, true, ctx);
        }
    }

    fn show_projects(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.heading("开源项目");
            if ui.button("刷新分类").clicked() {
                self.load_projects(ctx);
            }
        });
        ui.separator();

        let projects = self.projects.clone();
        let mut pick: Option<(Option<i64>, String)> = None;

        ui.columns(2, |cols| {
            egui::ScrollArea::vertical()
                .id_salt("proj_left")
                .show(&mut cols[0], |ui| {
                    if ui
                        .selectable_label(self.selected_project_id.is_none(), "最新项目")
                        .clicked()
                    {
                        pick = Some((None, "最新项目".to_string()));
                    }
                    ui.separator();
                    for cat in &projects {
                        let selected = self.selected_project_id == Some(cat.id);
                        if ui.selectable_label(selected, &cat.name).clicked() {
                            pick = Some((Some(cat.id), cat.name.clone()));
                        }
                    }
                });

            egui::ScrollArea::vertical()
                .id_salt("proj_right")
                .show(&mut cols[1], |ui| {
                    ui.label(
                        egui::RichText::new(&self.selected_project_name)
                            .strong()
                            .size(16.0),
                    );
                    ui.add_space(4.0);
                    let articles = self.project_articles.clone();
                    self.render_article_list(ui, &articles, None, false, ctx);
                    if !articles.is_empty() && !self.project_over {
                        if ui
                            .add_enabled(!self.loading, egui::Button::new("加载更多"))
                            .clicked()
                        {
                            self.load_project_articles(self.selected_project_id, false, ctx);
                        }
                    }
                });
        });

        if let Some((cid, name)) = pick {
            self.selected_project_id = cid;
            self.selected_project_name = name;
            self.load_project_articles(cid, true, ctx);
        }
    }

    fn show_navigation(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.heading("常用导航");
            if ui.button("刷新").clicked() {
                self.load_navigation(ctx);
            }
        });
        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            for group in &self.navigation {
                ui.label(egui::RichText::new(&group.name).strong().size(15.0));
                ui.horizontal_wrapped(|ui| {
                    for a in &group.articles {
                        if ui.button(&a.title).clicked() && is_safe_url(&a.link) {
                            let _ = open::that(&a.link);
                        }
                    }
                });
                ui.add_space(8.0);
            }
        });
    }

    fn show_search(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.heading("搜索文章");
        ui.horizontal(|ui| {
            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.search_query)
                    .hint_text("输入关键词…")
                    .desired_width(300.0),
            );
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.button("搜索").clicked() || enter {
                self.load_search(true, ctx);
            }
        });

        if !self.hot_keys.is_empty() {
            let mut clicked_key: Option<String> = None;
            ui.horizontal_wrapped(|ui| {
                ui.label("热词：");
                for k in &self.hot_keys {
                    if ui.small_button(k).clicked() {
                        clicked_key = Some(k.clone());
                    }
                }
            });
            if let Some(k) = clicked_key {
                self.search_query = k;
                self.load_search(true, ctx);
            }
        }
        ui.separator();

        let articles = self.search_articles.clone();
        egui::ScrollArea::vertical().show(ui, |ui| {
            self.render_article_list(ui, &articles, None, false, ctx);
            if !articles.is_empty() && !self.search_over {
                if ui
                    .add_enabled(!self.loading, egui::Button::new("加载更多"))
                    .clicked()
                {
                    self.load_search(false, ctx);
                }
            }
        });
    }

    fn show_mine(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.heading("个人中心");
        ui.separator();

        if let Some(profile) = self.profile.clone() {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("用户：{}", profile.name))
                        .strong()
                        .size(16.0),
                );
                ui.label(format!("积分：{}", profile.coins));
                ui.label(format!("排名：{}", profile.rank));
                if ui.button("退出登录").clicked() {
                    self.logout(ctx);
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(self.mine_sub_tab == MineSubTab::Favorites, "我的收藏")
                    .clicked()
                {
                    self.mine_sub_tab = MineSubTab::Favorites;
                    self.load_favorites(true, ctx);
                }
                if ui
                    .selectable_label(self.mine_sub_tab == MineSubTab::Shares, "我的分享")
                    .clicked()
                {
                    self.mine_sub_tab = MineSubTab::Shares;
                    self.load_shares(true, ctx);
                }
            });
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| match self.mine_sub_tab {
                MineSubTab::Favorites => {
                    let list = self.favorites.clone();
                    self.render_article_list(ui, &list, None, true, ctx);
                    if !list.is_empty() && !self.favorites_over {
                        if ui
                            .add_enabled(!self.loading, egui::Button::new("加载更多"))
                            .clicked()
                        {
                            self.load_favorites(false, ctx);
                        }
                    }
                }
                MineSubTab::Shares => {
                    let list = self.shares.clone();
                    self.render_article_list(ui, &list, None, false, ctx);
                    if !list.is_empty() && !self.shares_over {
                        if ui
                            .add_enabled(!self.loading, egui::Button::new("加载更多"))
                            .clicked()
                        {
                            self.load_shares(false, ctx);
                        }
                    }
                }
            });
        } else {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.is_register_mode, false, "登录");
                ui.selectable_value(&mut self.is_register_mode, true, "注册");
            });
            ui.add_space(8.0);
            egui::Grid::new("auth_grid")
                .num_columns(2)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    ui.label("用户名：");
                    ui.text_edit_singleline(&mut self.username);
                    ui.end_row();
                    ui.label("密码：");
                    ui.add(egui::TextEdit::singleline(&mut self.password).password(true));
                    ui.end_row();
                    if self.is_register_mode {
                        ui.label("确认密码：");
                        ui.add(egui::TextEdit::singleline(&mut self.repassword).password(true));
                        ui.end_row();
                    }
                });
            ui.add_space(8.0);
            let label = if self.is_register_mode {
                "注册并登录"
            } else {
                "登录"
            };
            if ui
                .add_enabled(!self.loading, egui::Button::new(label))
                .clicked()
            {
                self.submit_auth(ctx);
            }
        }
    }
}

impl eframe::App for WanApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_messages(ctx);

        egui::TopBottomPanel::top("top_nav").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("WAN   /   玩安卓")
                        .size(20.)
                        .color(egui::Color32::from_rgb(85, 236, 210))
                        .strong(),
                );
                ui.separator();
                for (tab, label) in [
                    (Tab::Home, "首页"),
                    (Tab::Tree, "体系"),
                    (Tab::Projects, "项目"),
                    (Tab::Navigation, "导航"),
                    (Tab::Search, "搜索"),
                    (Tab::Mine, "我的"),
                ] {
                    if ui.selectable_label(self.tab == tab, label).clicked() && self.tab != tab {
                        self.tab = tab;
                        match tab {
                            Tab::Home if self.home_articles.is_empty() => {
                                self.load_home(true, ctx);
                            }
                            Tab::Tree if self.tree.is_empty() => {
                                self.load_tree(ctx);
                            }
                            Tab::Projects if self.projects.is_empty() => {
                                self.load_projects(ctx);
                                self.load_project_articles(None, true, ctx);
                            }
                            Tab::Navigation if self.navigation.is_empty() => {
                                self.load_navigation(ctx);
                            }
                            Tab::Search if self.hot_keys.is_empty() => {
                                self.load_hot_keys(ctx);
                            }
                            _ => {}
                        }
                    }
                }
            });
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if self.loading {
                    ui.spinner();
                }
                let color = if self.is_error {
                    egui::Color32::from_rgb(210, 60, 60)
                } else {
                    ui.visuals().text_color()
                };
                ui.colored_label(color, &self.status);
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| match self.tab {
            Tab::Home => self.show_home(ui, ctx),
            Tab::Tree => self.show_tree(ui, ctx),
            Tab::Projects => self.show_projects(ui, ctx),
            Tab::Navigation => self.show_navigation(ui, ctx),
            Tab::Search => self.show_search(ui, ctx),
            Tab::Mine => self.show_mine(ui, ctx),
        });
    }
}

fn is_safe_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

fn install_chinese_fonts(ctx: &egui::Context) {
    let candidates = [
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\simsun.ttc",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = egui::FontDefinitions::default();
            fonts
                .font_data
                .insert("cjk".to_owned(), egui::FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "cjk".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push("cjk".to_owned());
            ctx.set_fonts(fonts);
            return;
        }
    }
}
