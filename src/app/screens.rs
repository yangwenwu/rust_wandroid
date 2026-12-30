use super::*;

const TABS: [(Tab, &str, &str); 6] = [
    (Tab::Home, "首页", "home"),
    (Tab::Tree, "知识体系", "layers"),
    (Tab::Projects, "开源项目", "projects"),
    (Tab::Navigation, "网站导航", "discover"),
    (Tab::Search, "搜索", "search"),
    (Tab::Mine, "我的", "user"),
];

impl WanApp {
    pub(super) fn change_tab(&mut self, tab: Tab, ctx: &Context) {
        if self.loading || self.changing.is_some() {
            return;
        }
        self.tab = tab;
        self.preview = None;
        self.set_status("", false);
        match tab {
            Tab::Home if self.home_articles.is_empty() || self.cached => self.load_home(true, ctx),
            Tab::Tree if self.tree.is_empty() => self.load_tree(ctx),
            Tab::Projects if self.projects.is_empty() => self.load_projects(ctx),
            Tab::Navigation if self.navigation.is_empty() => self.load_navigation(ctx),
            Tab::Search => {
                self.focus_search = true;
                if self.hot_keys.is_empty() {
                    self.load_hot_keys(ctx);
                }
            }
            Tab::Mine if self.profile.is_some() => self.account_feed(true, ctx),
            _ => {}
        }
    }

    fn account_feed(&mut self, reset: bool, ctx: &Context) {
        if self.mine_sub_tab == MineSubTab::Favorites {
            self.load_favorites(reset, ctx)
        } else {
            self.load_shares(reset, ctx)
        }
    }

    fn refresh(&mut self, reset: bool, ctx: &Context) {
        if self.loading || self.changing.is_some() {
            return;
        }
        match self.tab {
            Tab::Home => self.load_home(reset, ctx),
            Tab::Tree => {
                if let Some(id) = self.selected_tree_id {
                    self.load_tree_articles(id, reset, ctx)
                } else {
                    self.load_tree(ctx)
                }
            }
            Tab::Projects if self.projects.is_empty() => self.load_projects(ctx),
            Tab::Projects => self.load_project_articles(self.selected_project_id, reset, ctx),
            Tab::Navigation => self.load_navigation(ctx),
            Tab::Search if self.search_term.is_empty() => self.load_hot_keys(ctx),
            Tab::Search => {
                if reset {
                    self.search_query = self.search_term.clone();
                }
                self.load_search(reset, ctx);
            }
            Tab::Mine if self.profile.is_some() => self.account_feed(reset, ctx),
            _ => {}
        }
    }

    fn search(&mut self, ctx: &Context) {
        if self.loading || self.changing.is_some() {
            return;
        }
        if self.search_query.trim().is_empty() {
            self.change_tab(Tab::Search, ctx);
            return;
        }
        self.tab = Tab::Search;
        self.focus_search = false;
        self.load_search(true, ctx);
    }

    fn open(&mut self, url: &str, internal: bool) {
        if !browser::safe(url) {
            self.set_status("无效的网页地址", true);
            return;
        }
        if internal && cfg!(windows) {
            self.pending_url = Some(url.to_owned());
        } else if open::that(url).is_err() {
            self.set_status("无法启动默认浏览器", true);
        }
    }

    fn sidebar(&mut self, ctx: &Context) {
        let width = if ctx.screen_rect().width() < 970. {
            175.
        } else {
            201.
        };
        SidePanel::left("rail")
            .exact_width(width)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                Frame::new()
                    .fill(SIDE)
                    .inner_margin(Margin::symmetric(15, 21)),
            )
            .show(ctx, |ui| {
                let width = ui.available_width();
                let (r, _) = ui.allocate_exact_size(vec2(width, 44.), Sense::hover());
                self.art.mark(
                    ui,
                    Rect::from_min_size(r.min + vec2(4., 2.), Vec2::splat(40.)),
                );
                label(
                    ui,
                    r.left_center() + vec2(52., -7.),
                    "WanAndroid",
                    if width > 153. { 18. } else { 16. },
                    INK,
                );
                label(ui, r.left_center() + vec2(53., 12.), "R U S T", 10., FIRE);
                ui.add_space(14.);
                ui.horizontal(|ui| {
                    ui.add_space(12.);
                    ui.label(RichText::new("内容探索").size(12.).color(SUB));
                });
                for (tab, title, icon) in TABS {
                    let (r, resp) = ui.allocate_exact_size(vec2(width, 44.), Sense::click());
                    let on = self.tab == tab;
                    let t = ctx.animate_bool(resp.id, resp.hovered() || on);
                    let color = if on { BG } else { SUB.lerp_to_gamma(INK, t) };
                    if on {
                        ui.painter().rect_filled(r, 12, FIRE);
                        ui.painter()
                            .circle_filled(r.right_center() - vec2(16., 0.), 3., BG);
                    } else {
                        ui.painter().rect_filled(r, 12, CARD.gamma_multiply(t));
                    }
                    self.art.icon(
                        ui,
                        icon,
                        r.left_center() + vec2(25. + t * 2., 0.),
                        19.,
                        color,
                    );
                    label(
                        ui,
                        r.left_center() + vec2(49. + t * 2., 0.),
                        title,
                        15.,
                        color,
                    );
                    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        self.change_tab(tab, ctx);
                    }
                }
                if ui.available_height() > 272. {
                    ui.add_space(9.);
                    ui.separator();
                    ui.add_space(6.);
                    ui.horizontal(|ui| {
                        ui.add_space(12.);
                        ui.label(RichText::new("快捷搜索").size(12.).color(SUB));
                    });
                    for (word, color) in [
                        ("Kotlin", Color32::from_rgb(203, 140, 255)),
                        ("Compose", AQUA),
                        ("Flutter", Color32::from_rgb(98, 174, 255)),
                        ("AI", FIRE),
                    ] {
                        let (r, resp) = ui.allocate_exact_size(vec2(width, 28.), Sense::click());
                        ui.painter()
                            .circle_filled(r.left_center() + vec2(24., 0.), 4., color);
                        label(
                            ui,
                            r.left_center() + vec2(48., 0.),
                            word,
                            14.,
                            if resp.hovered() { color } else { SUB },
                        );
                        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() && !self.loading
                        {
                            self.search_query = word.into();
                            self.search(ctx);
                        }
                    }
                }
                #[cfg(windows)]
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    let before = self.prefs.inside;
                    ComboBox::from_id_salt("reader")
                        .width(width)
                        .selected_text(if before {
                            "应用内打开"
                        } else {
                            "系统浏览器"
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.prefs.inside, false, "系统浏览器");
                            ui.selectable_value(&mut self.prefs.inside, true, "应用内打开");
                        });
                    if self.prefs.inside != before {
                        write_local("settings.json", &self.prefs);
                    }
                    ui.label(RichText::new("原文打开方式").color(SUB).size(12.));
                });
            });
    }

    fn header(&mut self, ui: &mut Ui, ctx: &Context) {
        let name = TABS.iter().find(|x| x.0 == self.tab).unwrap().1;
        ui.horizontal(|ui| {
            ui.set_height(40.);
            ui.label(RichText::new(name).strong().color(INK).size(24.));
            if self.loading || self.changing.is_some() {
                ui.spinner();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let clicked = ui
                    .add_enabled(!self.loading, primary("  搜索  ").min_size(vec2(68., 38.)))
                    .clicked();
                let edit = Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0_f32, EDGE))
                    .corner_radius(11)
                    .inner_margin(Margin::symmetric(12, 4))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width().min(318.));
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            let (icon, _) =
                                ui.allocate_exact_size(Vec2::splat(18.), Sense::hover());
                            self.art.icon(ui, "search", icon.center(), 17., SUB);
                            ui.add(
                                TextEdit::singleline(&mut self.search_query)
                                    .frame(false)
                                    .hint_text("搜索文章、项目或关键词      Ctrl + K")
                                    .desired_width(f32::INFINITY),
                            )
                        })
                        .inner
                    })
                    .inner;
                if self.focus_search || ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::K)) {
                    self.focus_search = false;
                    edit.request_focus();
                }
                if clicked || (edit.lost_focus() && ctx.input(|i| i.key_pressed(Key::Enter))) {
                    self.search(ctx);
                }
            });
        });
        ui.add_space(7.);
    }

    fn banner(&mut self, ui: &mut Ui, ctx: &Context) {
        let now = ctx.input(|i| i.time);
        let count = self.banners.len().max(3);
        self.banner %= count;
        let w = ui.available_width();
        let h = (w / 4.48)
            .clamp(150., 270.)
            .min((ctx.screen_rect().height() * 0.32).max(150.));
        let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
        let hovered = resp.contains_pointer();
        let t = ctx.animate_bool(resp.id, hovered);
        if hovered || self.preview.is_some() || !ctx.input(|i| i.focused) {
            self.next_auto = now + 8.;
        }
        ctx.request_repaint_after(Duration::from_millis(450));
        let mut next = None;
        if now > self.next_auto && self.preview.is_none() {
            next = Some((self.banner + 1) % count);
        }
        let fade = ((now - self.switched) * 2.8).clamp(0., 1.) as f32;
        if fade < 1. {
            self.art.tile(ui, r, self.previous % 3, true, 1., 1.);
            ctx.request_repaint();
        }
        self.art
            .tile(ui, r, self.banner % 3, true, 1. + 0.015 * t, fade);
        let fallback = [
            (
                "一起来做个 App 吧",
                "https://www.wanandroid.com/blog/show/2",
            ),
            ("探索开发者网站导航", "https://www.wanandroid.com/navi"),
            ("玩 Android 技术社区", "https://www.wanandroid.com/index"),
        ];
        let (title, url) = self
            .banners
            .get(self.banner)
            .map(|b| (b.title.as_str(), b.url.as_str()))
            .unwrap_or(fallback[self.banner % 3]);
        let x = r.left() + if w > 735. { 34. } else { 21. };
        let y = r.center().y;
        self.art
            .icon(ui, "spark-on", pos2(x + 9., y - 54.), 18., FIRE);
        label(ui, pos2(x + 25., y - 54.), "今日推荐", 14., FIRE);
        let font = (w / 31.).clamp(20., 31.);
        lines(
            ui,
            Rect::from_min_size(pos2(x, y - 37.), vec2(w * 0.56, 45.)),
            title,
            font,
            INK,
            1,
        );
        let cta = Rect::from_min_size(pos2(x, y + 21.), vec2(121., 37.));
        ui.painter()
            .rect_filled(cta, 18, FIRE.lerp_to_gamma(INK, t * 0.26));
        label(ui, cta.left_center() + vec2(18., 0.), "查看详情", 14., BG);
        self.art.icon(
            ui,
            "next",
            cta.right_center() - vec2(21. - 3. * t, 0.),
            15.,
            BG,
        );
        let mut dot = r.center_bottom() - vec2(count as f32 * 7. + 5., 19.);
        for i in 0..count {
            let size = if i == self.banner { 23. } else { 7. };
            let pill = Rect::from_min_size(dot, vec2(size, 6.));
            ui.painter().rect_filled(
                pill,
                3,
                if i == self.banner {
                    FIRE
                } else {
                    Color32::from_white_alpha(150)
                },
            );
            if ui
                .interact(pill.expand(3.), resp.id.with(i), Sense::click())
                .clicked()
            {
                next = Some(i);
            }
            dot.x += size + 7.;
        }
        for i in 0..2 {
            let center = r.right_bottom() - vec2(80. - i as f32 * 40., 32.);
            let arrow = ui.interact(
                Rect::from_center_size(center, Vec2::splat(34.)),
                resp.id.with(("arrow", i)),
                Sense::click(),
            );
            ui.painter().circle_filled(
                center,
                16.,
                if arrow.hovered() {
                    FIRE
                } else {
                    Color32::from_black_alpha(170)
                },
            );
            ui.painter().circle_stroke(
                center,
                16.,
                Stroke::new(1.0_f32, Color32::from_white_alpha(100)),
            );
            self.art
                .icon(ui, "next", center, if i == 0 { -16. } else { 16. }, INK);
            if arrow.clicked() {
                next = Some((self.banner + if i == 0 { count - 1 } else { 1 }) % count);
            }
        }
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() && next.is_none() {
            self.open(&url.to_owned(), self.prefs.inside);
        }
        if let Some(i) = next {
            self.previous = self.banner;
            self.banner = i;
            self.switched = now;
            self.next_auto = now + 8.;
            ctx.request_repaint();
        }
        ui.add_space(6.);
    }
    fn filters(&mut self, ui: &mut Ui, ctx: &Context) {
        let mut selected = None;
        let mut choices: Vec<(i64, String)> = Vec::new();
        let title = match self.tab {
            Tab::Home => if self.cached {
                "首页缓存"
            } else {
                "最新文章"
            }
            .to_string(),
            Tab::Tree => {
                for node in &self.tree {
                    for child in &node.children {
                        choices.push((child.id, format!("{}  /  {}", node.name, child.name)));
                    }
                }
                selected = self.selected_tree_id;
                "选择分类".to_string()
            }
            Tab::Projects => {
                choices.push((-1, "最新项目".into()));
                choices.extend(self.projects.iter().map(|c| (c.id, c.name.clone())));
                selected = Some(self.selected_project_id.unwrap_or(-1));
                self.selected_project_name.clone()
            }
            Tab::Navigation => {
                choices.extend(
                    self.navigation
                        .iter()
                        .enumerate()
                        .map(|(i, g)| (i as i64, g.name.clone())),
                );
                selected = Some(self.group as i64);
                "选择分组".to_string()
            }
            Tab::Search => {
                if self.search_term.is_empty() {
                    "热门搜索".to_string()
                } else {
                    format!("“{}” 的搜索结果", short(&self.search_term, 14))
                }
            }
            Tab::Mine => String::new(),
        };
        ui.horizontal(|ui| {
            ui.set_height(36.);
            if self.tab == Tab::Mine {
                for (sub, text) in [
                    (MineSubTab::Favorites, "我的收藏"),
                    (MineSubTab::Shares, "我的分享"),
                ] {
                    if ui
                        .add_enabled(
                            !self.loading,
                            Button::new(text).selected(sub == self.mine_sub_tab),
                        )
                        .clicked()
                    {
                        self.mine_sub_tab = sub;
                        self.account_feed(true, ctx);
                    }
                }
            } else if !choices.is_empty() {
                let current = short(
                    choices
                        .iter()
                        .find(|c| Some(c.0) == selected)
                        .map_or(&title, |c| &c.1),
                    29,
                );
                let mut pick = None;
                ui.add_enabled_ui(!self.loading, |ui| {
                    ComboBox::from_id_salt(("category", self.tab))
                        .width(310.)
                        .height(350.)
                        .selected_text(current)
                        .show_ui(ui, |ui| {
                            for (id, name) in choices {
                                if ui.selectable_label(Some(id) == selected, &name).clicked() {
                                    pick = Some((id, name));
                                }
                            }
                        });
                });
                if let Some((id, name)) = pick {
                    match self.tab {
                        Tab::Tree => {
                            self.selected_tree_id = Some(id);
                            self.selected_tree_name = name;
                            self.tree_articles.clear();
                            self.tree_over = true;
                            self.load_tree_articles(id, true, ctx);
                        }
                        Tab::Projects => {
                            self.selected_project_id = (id >= 0).then_some(id);
                            self.selected_project_name = name;
                            self.project_articles.clear();
                            self.project_over = true;
                            self.load_project_articles(self.selected_project_id, true, ctx);
                        }
                        Tab::Navigation => self.group = id as usize,
                        _ => {}
                    }
                }
            } else {
                ui.label(RichText::new(title).size(19.).strong());
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let before = self.prefs.list;
                if self.art.tool(ui, "list", "紧凑列表", before) {
                    self.prefs.list = true;
                }
                if self.art.tool(ui, "grid", "卡片视图", !before) {
                    self.prefs.list = false;
                }
                if before != self.prefs.list {
                    write_local("settings.json", &self.prefs);
                }
                if self.art.tool(ui, "refresh", "刷新  F5", false) {
                    self.refresh(true, ctx);
                }
            });
        });
        if self.tab == Tab::Search && !self.search_term.is_empty() && !self.hot_keys.is_empty() {
            ui.horizontal_wrapped(|ui| {
                for word in self.hot_keys.iter().take(10).cloned().collect::<Vec<_>>() {
                    if ui
                        .add_enabled(!self.loading, Button::new(&word).corner_radius(16))
                        .clicked()
                    {
                        self.search_query = word;
                        self.search(ctx);
                    }
                }
            });
        }
    }

    fn articles(&self) -> (&[Article], bool) {
        match self.tab {
            Tab::Home => (&self.home_articles, self.home_over),
            Tab::Tree => (&self.tree_articles, self.tree_over),
            Tab::Projects => (&self.project_articles, self.project_over),
            Tab::Navigation => (
                self.navigation
                    .get(self.group)
                    .map_or(&[][..], |g| &g.articles),
                true,
            ),
            Tab::Search => (&self.search_articles, self.search_over),
            Tab::Mine if self.mine_sub_tab == MineSubTab::Favorites => {
                (&self.favorites, self.favorites_over)
            }
            Tab::Mine => (&self.shares, self.shares_over),
        }
    }

    fn in_favorites(&self) -> bool {
        self.tab == Tab::Mine && self.mine_sub_tab == MineSubTab::Favorites
    }

    fn discover_keywords(&mut self, ui: &mut Ui, ctx: &Context) {
        let mut selected = None;
        ScrollArea::vertical().id_salt("discover").show(ui, |ui| {
            let gap = 12.;
            let w = (ui.available_width() - gap) / 2.;
            for (row, pair) in self.hot_keys.chunks(2).enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (col, word) in pair.iter().enumerate() {
                        let n = row * 2 + col;
                        let accent = [
                            FIRE,
                            AQUA,
                            Color32::from_rgb(186, 158, 255),
                            Color32::from_rgb(255, 192, 101),
                        ][n % 4];
                        let (r, response) = ui.allocate_exact_size(vec2(w, 82.), Sense::click());
                        let response = response
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .on_hover_text(word);
                        let t = ctx.animate_bool(response.id, response.hovered());
                        let p = ui.painter();
                        p.rect_filled(r, 14, CARD);
                        p.rect_stroke(
                            r,
                            14,
                            Stroke::new(1.0_f32, EDGE.lerp_to_gamma(accent, t)),
                            StrokeKind::Inside,
                        );
                        let art = Rect::from_center_size(
                            r.right_center() - vec2(51., 0.),
                            vec2(80., 60.),
                        );
                        self.art.tile(ui, art, n % 8, false, 1. + t * 0.08, 1.);
                        let pos = r.min + vec2(18., 13.);
                        p.text(
                            pos,
                            Align2::LEFT_TOP,
                            format!("TOP   {:02}", n + 1),
                            FontId::proportional(12.),
                            accent,
                        );
                        let mut job = eframe::egui::text::LayoutJob::simple_singleline(
                            word.clone(),
                            FontId::proportional(20.),
                            INK,
                        );
                        job.wrap = eframe::egui::text::TextWrapping::truncate_at_width(w - 120.);
                        p.galley(pos + vec2(0., 24.), p.layout_job(job), INK);
                        if response.clicked() && !self.loading {
                            selected = Some(word.clone());
                        }
                    }
                });
                ui.add_space(5.);
            }
        });
        if let Some(word) = selected {
            self.search_query = word;
            self.search(ctx);
        }
    }

    fn feed(&mut self, ui: &mut Ui, ctx: &Context) {
        let grid = !self.prefs.list;
        let favorites = self.in_favorites();
        let (articles, over) = self.articles();
        let pinned = if self.tab == Tab::Home {
            self.top_articles.as_slice()
        } else {
            &[]
        };
        let mut ids = std::collections::HashSet::new();
        let entries: Vec<_> = pinned
            .iter()
            .map(|a| (a, true))
            .chain(articles.iter().map(|a| (a, false)))
            .filter(|(a, _)| ids.insert(&a.link))
            .collect();
        if entries.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space((ui.available_height() / 2. - 100.).max(6.));
                let (r, _) = ui.allocate_exact_size(vec2(206., 103.), Sense::hover());
                self.art.tile(
                    ui,
                    r,
                    if self.tab == Tab::Search { 8 } else { 6 },
                    false,
                    1.,
                    1.,
                );
                ui.add_space(4.);
                let hint = if self.loading {
                    "正在加载…"
                } else if self.is_error {
                    "网络连接失败"
                } else if self.tab == Tab::Search && self.search_term.is_empty() {
                    "输入技术关键词，或选择上方的热搜"
                } else {
                    "暂时没有内容"
                };
                ui.label(RichText::new(hint).color(SUB).size(16.));
                if !self.loading && self.is_error && ui.add(primary("重新加载")).clicked() {
                    self.refresh(true, ctx);
                }
            });
            return;
        }
        let mut chosen = None;
        let mut more = false;
        let id = (
            self.tab,
            self.selected_tree_id,
            self.selected_project_id,
            self.group,
            &self.search_term,
            self.mine_sub_tab,
            grid,
        );
        ScrollArea::vertical()
            .id_salt(id)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(3.);
                let width = ui.available_width() - 5.;
                let gap = 16.;
                let cols = columns(width, grid);
                let w = (width + gap) / cols as f32 - gap;
                let h = if grid {
                    ((w - 20.) * 0.47).clamp(108., 185.) + 119.
                } else {
                    107.
                };
                let n = entries.len().div_ceil(cols);
                let (bounds, _) =
                    ui.allocate_exact_size(vec2(width, n as f32 * (h + gap) - gap), Sense::hover());
                let mut last = [usize::MAX; 2];
                for (i, (a, top)) in entries.iter().enumerate() {
                    let preferred = topic(a, *top).0;
                    let cover = if last.contains(&preferred) {
                        let alternatives = [8, 1, 2, 5, 0, 4];
                        (0..alternatives.len())
                            .map(|n| alternatives[(i + n) % alternatives.len()])
                            .find(|k| !last.contains(k))
                            .unwrap_or(preferred)
                    } else {
                        preferred
                    };
                    last = [last[1], cover];
                    let start = bounds.min
                        + vec2((i % cols) as f32 * (w + gap), (i / cols) as f32 * (h + gap));
                    let rect = Rect::from_min_size(start, vec2(w, h));
                    if let Some(action) =
                        self.art
                            .card(ui, rect, a, *top, grid, favorites || a.collected, cover)
                    {
                        chosen = Some((action, (*a).clone(), *top, cover));
                    }
                }
                if !over {
                    ui.vertical_centered(|ui| {
                        ui.add_space(5.);
                        more = ui
                            .add_enabled(!self.loading, Button::new("   加载更多   "))
                            .clicked();
                        ui.add_space(12.);
                    });
                }
            });
        if more {
            self.refresh(false, ctx);
        }
        if let Some((action, article, top, cover)) = chosen {
            match action {
                Action::Preview => {
                    self.preview = Some(article);
                    self.preview_top = top;
                    self.preview_art = Some(cover);
                    self.copied = false;
                }
                Action::Open => self.open(&article.link, self.prefs.inside),
                Action::Save => self.toggle_collect(&article, favorites, ctx),
            }
        }
    }

    fn account(&mut self, ui: &mut Ui, ctx: &Context) -> bool {
        if let Some(user) = self.profile.clone() {
            Frame::new()
                .fill(CARD)
                .corner_radius(14)
                .inner_margin(14)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (avatar, _) = ui.allocate_exact_size(Vec2::splat(44.), Sense::hover());
                        self.art.mark(ui, avatar);
                        ui.label(
                            RichText::new(short(&user.name, 12))
                                .strong()
                                .color(INK)
                                .size(18.),
                        );
                        ui.colored_label(
                            FIRE,
                            format!("积分  {}     排名  {}", user.coins, user.rank),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    !self.loading && self.changing.is_none(),
                                    Button::new("退出登录"),
                                )
                                .clicked()
                            {
                                self.logout(ctx);
                            }
                        });
                    });
                });
            return true;
        }
        ScrollArea::vertical().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space((ui.available_height() / 2. - 228.).max(2.));
                let r = ui.available_rect_before_wrap();
                let card =
                    Rect::from_center_size(pos2(r.center().x, r.top() + 202.), vec2(388., 404.));
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(card)
                        .layout(Layout::top_down(Align::Min)),
                    |ui| {
                        Frame::new()
                            .inner_margin(23)
                            .corner_radius(18)
                            .fill(CARD)
                            .stroke(Stroke::new(1.0_f32, EDGE))
                            .show(ui, |ui| {
                                ui.set_width(342.);
                                let (r, _) =
                                    ui.allocate_exact_size(vec2(342., 88.), Sense::hover());
                                self.art.tile(ui, r, 0, true, 1., 1.);
                                ui.add_space(4.);
                                ui.label(
                                    RichText::new(if self.is_register_mode {
                                        "创建玩 Android 账号"
                                    } else {
                                        "登录玩 Android"
                                    })
                                    .strong()
                                    .color(INK)
                                    .size(21.),
                                );
                                fn field<'a>(
                                    value: &'a mut String,
                                    hint: &str,
                                    password: bool,
                                ) -> TextEdit<'a> {
                                    TextEdit::singleline(value)
                                        .password(password)
                                        .hint_text(hint)
                                        .desired_width(f32::INFINITY)
                                        .margin(Margin::symmetric(12, 10))
                                }
                                ui.add(field(&mut self.username, "用户名", false));
                                let mut enter =
                                    ui.add(field(&mut self.password, "密码", true)).lost_focus();
                                if self.is_register_mode {
                                    enter = ui
                                        .add(field(&mut self.repassword, "再次输入密码", true))
                                        .lost_focus();
                                }
                                ui.horizontal(|ui| {
                                    let name = if self.is_register_mode {
                                        "注册并登录"
                                    } else {
                                        "登录"
                                    };
                                    if !self.loading
                                        && (ui
                                            .add(primary(name).min_size(vec2(164., 37.)))
                                            .clicked()
                                            || (enter && ui.input(|i| i.key_pressed(Key::Enter))))
                                    {
                                        self.submit_auth(ctx);
                                    }
                                    if ui
                                        .link(if self.is_register_mode {
                                            "使用已有账号"
                                        } else {
                                            "注册新账号"
                                        })
                                        .clicked()
                                    {
                                        self.repassword.clear();
                                        self.is_register_mode = !self.is_register_mode;
                                    }
                                });
                            });
                    },
                );
            });
        });
        false
    }
    fn preview_panel(&mut self, ctx: &Context) {
        let Some(a) = self.preview.clone() else {
            return;
        };
        let favorites = self.in_favorites();
        let mut close = false;
        let panel = Frame::new()
            .fill(SIDE)
            .inner_margin(22)
            .corner_radius(20)
            .stroke(Stroke::new(1.0_f32, EDGE));
        let modal = Modal::new("preview".into())
            .frame(panel)
            .backdrop_color(Color32::from_black_alpha(170))
            .show(ctx, |ui| {
                ui.set_width(486.);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("文章预览").strong().color(INK).size(19.));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        close = ui.button("关闭   Esc").clicked();
                    });
                });
                let (idx, tag, color) = topic(&a, self.preview_top);
                let (pic, _) = ui.allocate_exact_size(
                    vec2(486., (ctx.screen_rect().height() * 0.28).min(222.)),
                    Sense::hover(),
                );
                self.art
                    .tile(ui, pic, self.preview_art.unwrap_or(idx), false, 1., 1.);
                ScrollArea::vertical()
                    .max_height(
                        (ctx.screen_rect().height() - pic.height() - 220.).clamp(105., 240.),
                    )
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.colored_label(color, tag);
                            ui.colored_label(SUB, format!("{}    {}", a.author, a.date));
                        });
                        ui.label(RichText::new(&a.title).strong().color(INK).size(21.));
                        if !a.description.is_empty() {
                            ui.label(RichText::new(&a.description).color(SUB));
                        }
                        if let Ok(url) = url::Url::parse(&a.link) {
                            ui.colored_label(SUB, url.host_str().unwrap_or(""));
                        }
                    });
                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .button(if self.copied {
                            "已复制"
                        } else {
                            "复制链接"
                        })
                        .clicked()
                    {
                        ctx.copy_text(a.link.clone());
                        self.copied = true;
                    }
                    if a.id > 0
                        && ui
                            .add_enabled(
                                self.changing.is_none(),
                                Button::new(if favorites || a.collected {
                                    "取消收藏"
                                } else {
                                    "收藏"
                                }),
                            )
                            .clicked()
                    {
                        self.toggle_collect(&a, favorites, ctx);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let inside = self.prefs.inside && cfg!(windows);
                        let text = |inner| {
                            if inner {
                                "应用内打开"
                            } else {
                                "系统浏览器打开"
                            }
                        };
                        if ui.add(primary(text(inside))).clicked() {
                            self.open(&a.link, inside);
                        }
                        #[cfg(windows)]
                        if ui.button(text(!inside)).clicked() {
                            self.open(&a.link, !inside);
                        }
                    });
                });
            });
        if close || modal.should_close() {
            self.preview = None;
        }
    }

    fn body(&mut self, ctx: &Context) {
        self.sidebar(ctx);
        CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(
                if ctx.screen_rect().width() < 970. {
                    18
                } else {
                    29
                },
                19,
            )))
            .show(ctx, |ui| {
                self.header(ui, ctx);
                if self.tab == Tab::Home {
                    self.banner(ui, ctx);
                }
                if self.is_error
                    && (!self.articles().0.is_empty()
                        || self.tab == Tab::Mine
                        || !self.top_articles.is_empty() && self.tab == Tab::Home)
                {
                    ui.horizontal(|ui| {
                        if self.tab != Tab::Mine || self.profile.is_some() {
                            if ui.add_enabled(!self.loading, Button::new("重试")).clicked() {
                                self.refresh(true, ctx);
                            }
                        }
                        ui.add(Label::new(RichText::new(&self.status).color(FIRE)).truncate())
                            .on_hover_text(&self.status);
                    });
                }
                if self.tab == Tab::Mine && !self.account(ui, ctx) {
                    return;
                }
                self.filters(ui, ctx);
                if self.tab == Tab::Search
                    && self.search_term.is_empty()
                    && !self.hot_keys.is_empty()
                    && !self.is_error
                {
                    self.discover_keywords(ui, ctx);
                } else {
                    self.feed(ui, ctx);
                }
            });
        self.preview_panel(ctx);
        if let Some(url) = self.failed_url.clone() {
            let popup = Modal::new("web-error".into()).show(ctx, |ui| {
                ui.set_width(358.);
                ui.label("应用内阅读无法启动，请检查 WebView2 运行环境。");
                ui.horizontal(|ui| {
                    if ui.add(primary("系统浏览器打开")).clicked() {
                        self.failed_url = None;
                        self.open(&url, false);
                    }
                    if ui.button("关闭").clicked() {
                        self.failed_url = None;
                    }
                });
            });
            if popup.should_close() {
                self.failed_url = None;
            }
        }
    }
}

impl eframe::App for WanApp {
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        self.drain_messages(ctx);
        #[cfg(windows)]
        if let Some(reader) = &mut self.reader {
            if reader.render(ctx) {
                self.reader = None;
                ctx.request_repaint();
            }
            return;
        }
        if self.preview.is_none() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F5)) {
            self.refresh(true, ctx);
        }
        self.body(ctx);
        #[cfg(windows)]
        if let Some(url) = self.pending_url.take() {
            match browser::Reader::new(ctx, frame, &url) {
                Ok(reader) => self.reader = Some(reader),
                Err(_) => self.failed_url = Some(url),
            }
            ctx.request_repaint();
        }
    }
}
