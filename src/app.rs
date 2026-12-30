use crate::api::WanClient;
use crate::models::{ApiError, Article, Banner, Category, NavigationGroup, Page, Profile};
use crate::{browser, paint::*};
use eframe::egui::{self, *};
use std::time::Duration;
mod screens;
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Preferences {
    list: bool,
    inside: bool,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct Snapshot {
    banners: Vec<Banner>,
    top: Vec<Article>,
    articles: Vec<Article>,
}
fn read_local<T: serde::de::DeserializeOwned>(name: &str) -> Option<T> {
    serde_json::from_slice(&std::fs::read(browser::directory()?.join(name)).ok()?).ok()
}
fn write_local(name: &str, value: &impl serde::Serialize) {
    if let (Some(dir), Ok(data)) = (browser::directory(), serde_json::to_vec(value)) {
        let temp = dir.join(format!("{name}.tmp"));
        if std::fs::write(&temp, data).is_ok() {
            let _ = std::fs::rename(temp, dir.join(name));
        }
    }
}
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Tab {
    Home,
    Tree,
    Projects,
    Navigation,
    Search,
    Mine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
        query: String,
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
    art: Art,
    prefs: Preferences,
    cached: bool,
    preview: Option<Article>,
    preview_top: bool,
    preview_art: Option<usize>,
    copied: bool,
    pending_url: Option<String>,
    failed_url: Option<String>,
    #[cfg(windows)]
    reader: Option<browser::Reader>,
    banner: usize,
    previous: usize,
    switched: f64,
    next_auto: f64,
    group: usize,
    search_term: String,
    focus_search: bool,
    changing: Option<i64>,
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
        style(&cc.egui_ctx);

        let (tx, rx) = channel();
        let mut app = Self {
            art: Art::new(&cc.egui_ctx),
            prefs: read_local("settings.json").unwrap_or_default(),
            cached: false,
            preview: None,
            preview_top: false,
            preview_art: None,
            copied: false,
            pending_url: None,
            failed_url: None,
            #[cfg(windows)]
            reader: None,
            banner: 0,
            previous: 0,
            switched: -1.,
            next_auto: 9.,
            group: 0,
            search_term: String::new(),
            focus_search: false,
            changing: None,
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
            shares_page: 0,
            shares_over: true,
        };

        if let Some(data) = read_local::<Snapshot>("public-home.json") {
            app.top_articles = data.top;
            app.home_articles = data.articles;
            app.banners = data.banners;
            app.cached = true;
        }
        if std::env::args_os().any(|arg| arg == "--search") {
            app.change_tab(Tab::Search, &cc.egui_ctx);
        } else {
            app.load_home(true, &cc.egui_ctx);
        }
        app
    }

    fn set_status(&mut self, msg: impl Into<String>, is_error: bool) {
        self.status = msg.into();
        self.is_error = is_error;
    }

    fn forget_account(&mut self) {
        self.profile = None;
        self.client = WanClient::new();
        self.preview = None;
        self.favorites.clear();
        self.shares.clear();
        for list in [
            &mut self.top_articles,
            &mut self.home_articles,
            &mut self.tree_articles,
            &mut self.project_articles,
            &mut self.search_articles,
        ] {
            for article in list {
                article.collected = false;
            }
        }
        for entry in self.navigation.iter_mut().flat_map(|g| &mut g.articles) {
            entry.collected = false;
        }
    }

    fn handle_error(&mut self, err: ApiError) {
        if err.is_auth_expired() {
            self.forget_account();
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
            let (banners, top, res) = thread::scope(|scope| {
                let head = scope.spawn(|| {
                    if reset {
                        client.banners().unwrap_or_default()
                    } else {
                        Vec::new()
                    }
                });
                let pinned = scope.spawn(|| {
                    if reset {
                        client.top().unwrap_or_default()
                    } else {
                        Vec::new()
                    }
                });
                let res = client.home(page);
                (
                    head.join().unwrap_or_default(),
                    pinned.join().unwrap_or_default(),
                    res,
                )
            });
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
        self.loading = true;
        self.set_status("正在获取热搜…", false);
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(Msg::HotKeysLoaded(client.hot_keys()));
            ctx.request_repaint();
        });
    }

    fn load_search(&mut self, reset: bool, ctx: &egui::Context) {
        let query = if reset {
            self.search_query.trim().to_string()
        } else {
            self.search_term.clone()
        };
        if query.is_empty() {
            self.set_status("请输入搜索关键词", true);
            return;
        }
        if reset {
            self.search_articles.clear();
            self.search_over = true;
            self.search_term = query.clone();
        }
        self.loading = true;
        self.set_status(format!("正在搜索：{query}…"), false);
        let page = if reset { 0 } else { self.search_page + 1 };
        let client = self.client.clone();
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(Msg::SearchLoaded {
                query: query.clone(),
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
        let page = if reset { 0 } else { self.shares_page + 1 };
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
        if self.loading {
            return;
        }
        if self.profile.is_none() {
            self.preview = None;
            self.tab = Tab::Mine;
            self.set_status("登录后即可收藏文章", false);
            return;
        }
        if self.changing.is_some() || article.id <= 0 {
            return;
        }
        self.changing = Some(article.target_id());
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
                        if !banners.is_empty() {
                            self.banners = banners;
                            self.banner = 0;
                            self.switched = -1.;
                        }
                        if !top.is_empty() {
                            self.top_articles = top;
                        }
                    }
                    match page {
                        Ok(p) => {
                            if reset {
                                self.home_articles = p.articles;
                                self.home_page = 0;
                                self.cached = false;
                                if self.profile.is_none() && !self.home_articles.is_empty() {
                                    write_local(
                                        "public-home.json",
                                        &Snapshot {
                                            banners: self.banners.clone(),
                                            top: self.top_articles.clone(),
                                            articles: self.home_articles.clone(),
                                        },
                                    );
                                }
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
                            if let Some(c) =
                                self.tree.iter().flat_map(|t| &t.children).next().cloned()
                            {
                                self.selected_tree_id = Some(c.id);
                                self.selected_tree_name = c.name;
                                self.load_tree_articles(c.id, true, ctx);
                            }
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
                            self.load_project_articles(self.selected_project_id, true, ctx);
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
                            self.group = 0;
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
                    self.loading = false;
                    match res {
                        Ok(keys) => self.hot_keys = keys,
                        Err(e) => self.handle_error(e),
                    }
                }
                Msg::SearchLoaded { query, reset, page } => {
                    if query != self.search_term {
                        continue;
                    }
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
                            self.mine_sub_tab = MineSubTab::Favorites;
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
                    self.forget_account();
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
                                self.shares_page = 0;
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
                } => {
                    self.changing = None;
                    match res {
                        Ok(()) => {
                            if let Some(a) = &mut self.preview {
                                if a.target_id() == target_id {
                                    a.collected = new_collected;
                                }
                            }
                            for a in self.navigation.iter_mut().flat_map(|g| &mut g.articles) {
                                if a.target_id() == target_id {
                                    a.collected = new_collected;
                                }
                            }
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
                                if self.tab == Tab::Mine
                                    && self.mine_sub_tab == MineSubTab::Favorites
                                {
                                    self.preview = None;
                                }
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
                    }
                }
            }
        }
    }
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
