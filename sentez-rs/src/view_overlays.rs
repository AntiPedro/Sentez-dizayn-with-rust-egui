//! Ayarlar penceresi ve sohbet arama penceresi.
use crate::api::error_info;
use crate::app::*;
use crate::model::*;
use crate::theme::*;
use crate::ui::*;
use egui::*;

const TABS: [(SettingsTab, &str, &str, &str); 7] = [
    (SettingsTab::General, "Genel", "user", "profil ad isim enter gönder muhakeme düşünme karşılama"),
    (SettingsTab::Appearance, "Görünüm", "palette", "tema koyu açık sistem yazı boyutu font"),
    (SettingsTab::Instructions, "Talimatlar", "sparkles", "özel talimat sistem prompt kişiselleştirme hız yanıt demo"),
    (SettingsTab::Usage, "Kullanım", "chart-no-axes-column", "kullanım sayaç token mesaj istatistik"),
    (SettingsTab::Api, "API", "key-round", "anahtar key bağlantı model endpoint sentez token nvidia nim"),
    (SettingsTab::Data, "Veriler", "database", "sohbet dışa aktar sil temizle depolama gizlilik"),
    (SettingsTab::About, "Kısayollar ve hakkında", "keyboard", "kısayol klavye ctrl hakkında sürüm github"),
];

fn backdrop(ctx: &Context, id: &str) -> bool {
    let screen = ctx.screen_rect();
    let mut clicked = false;
    Area::new(Id::new(id)).order(Order::Middle).fixed_pos(screen.min).show(ctx, |ui| {
        let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(rect, 0.0, Color32::from_black_alpha(95));
        clicked = resp.clicked();
    });
    clicked
}

fn section(ui: &mut Ui, p: &Pal, title: &str, desc: Option<&str>, f: impl FnOnce(&mut Ui)) {
    ui.add_space(4.0);
    ui.label(rt(title, font_sb(14.0), p.fg));
    if let Some(d) = desc {
        ui.add_space(2.0);
        ui.add(Label::new(rt(d, font(13.0), p.muted)).wrap());
    }
    ui.add_space(10.0);
    Frame::new().stroke(Stroke::new(1.0_f32, p.line)).corner_radius(cr(16.0)).inner_margin(Margin::symmetric(16, 4)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
        f(ui);
    });
    ui.add_space(22.0);
}

fn row(ui: &mut Ui, p: &Pal, title: &str, desc: Option<&str>, last: bool, ctrl: impl FnOnce(&mut Ui)) {
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        let w = ui.available_width();
        ui.vertical(|ui| {
            ui.set_max_width(w * 0.58);
            ui.label(rt(title, font_m(14.0), p.fg));
            if let Some(d) = desc {
                ui.add_space(2.0);
                ui.add(Label::new(rt(d, font(13.0), p.muted)).wrap());
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ctrl(ui));
    });
    ui.add_space(12.0);
    if !last {
        hline(ui, p.line);
    }
}

impl App {
    pub fn draw_settings(&mut self, ctx: &Context) {
        if !self.settings_open {
            return;
        }
        let p = self.pal;
        let screen = ctx.screen_rect();
        let out_click = backdrop(ctx, "settings_bd");
        let size = vec2((screen.width() - 48.0).min(880.0), (screen.height() - 48.0).min(640.0));
        let pos = screen.center() - size / 2.0;
        let mut close = false;
        let resp = Area::new(Id::new("settings_modal")).order(Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
            Frame::new()
                .fill(p.panel)
                .stroke(Stroke::new(1.0_f32, p.line))
                .corner_radius(cr(24.0))
                .shadow(ctx.style().visuals.window_shadow)
                .show(ui, |ui| {
                    ui.set_min_size(size);
                    ui.set_max_size(size);
                    let rect = ui.max_rect();
                    let nav_w = if size.x < 640.0 { 150.0 } else { 208.0 };
                    let left = Rect::from_min_size(rect.min, vec2(nav_w, size.y));
                    let right = Rect::from_min_max(pos2(rect.left() + nav_w, rect.top()), rect.max);
                    ui.painter().rect_filled(left, CornerRadius { nw: 24, sw: 24, ne: 0, se: 0 }, p.side);
                    let mut l = ui.new_child(UiBuilder::new().max_rect(left.shrink2(vec2(12.0, 0.0))).layout(Layout::top_down(Align::Min)));
                    self.settings_nav(&mut l);
                    let mut r = ui.new_child(UiBuilder::new().max_rect(right.shrink2(vec2(28.0, 0.0))).layout(Layout::top_down(Align::Min)));
                    r.set_clip_rect(right);
                    close = self.settings_body(&mut r, ctx);
                });
        });
        let _ = resp;
        if close || out_click || ctx.input(|i| i.key_pressed(Key::Escape)) && self.conv_menu.is_none() && !self.model_menu {
            self.settings_open = false;
            self.confirm_delete_all = false;
        }
    }

    fn settings_nav(&mut self, ui: &mut Ui) {
        let p = self.pal;
        ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
        ui.add_space(20.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.label(rt("Ayarlar", font_sb(17.0), p.fg));
        });
        ui.add_space(12.0);
        field(ui, &p, &mut self.settings_q, "Ara…", ui.available_width(), false, false);
        ui.add_space(10.0);
        let q = lower_tr(self.settings_q.trim());
        for (tab, label, ic, kw) in TABS {
            if !q.is_empty() && !lower_tr(&format!("{label} {kw}")).contains(&q) {
                continue;
            }
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
            let resp = hand(resp);
            let active = self.settings_tab == tab;
            if active || resp.hovered() {
                ui.painter().rect_filled(rect, cr(12.0), if active { p.hover } else { p.surface });
            }
            paint_icon(ui, Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), Vec2::splat(16.0)), ic, if active { p.fg } else { p.muted });
            let t = crate::view_sidebar::ellipsize(ui, label, if active { font_m(14.0) } else { font(14.0) }, rect.width() - 52.0);
            ui.painter().text(pos2(rect.left() + 38.0, rect.center().y), Align2::LEFT_CENTER, t, if active { font_m(14.0) } else { font(14.0) }, p.fg);
            if resp.clicked() {
                self.settings_tab = tab;
            }
        }
    }

    fn settings_body(&mut self, ui: &mut Ui, ctx: &Context) -> bool {
        let p = self.pal;
        let mut close = false;
        let cur = TABS.iter().find(|t| t.0 == self.settings_tab).unwrap();
        ui.add_space(20.0);
        ui.horizontal(|ui| {
            ui.label(rt(cur.1, font_sb(20.0), p.fg));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon_btn(ui, &p, "x", 32.0, 17.0, false, p.surface).on_hover_text("Kapat").clicked() {
                    close = true;
                }
            });
        });
        ui.add_space(18.0);
        ScrollArea::vertical().id_salt("settings_scroll").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_width(ui.available_width() - 4.0);
            match self.settings_tab {
                SettingsTab::General => self.tab_general(ui),
                SettingsTab::Appearance => self.tab_appearance(ui),
                SettingsTab::Instructions => self.tab_instructions(ui),
                SettingsTab::Usage => self.tab_usage(ui),
                SettingsTab::Api => self.tab_api(ui, ctx),
                SettingsTab::Data => self.tab_data(ui),
                SettingsTab::About => self.tab_about(ui),
            }
            ui.add_space(20.0);
        });
        close
    }

    fn tab_general(&mut self, ui: &mut Ui) {
        let p = self.pal;
        section(ui, &p, "Profil", None, |ui| {
            row(ui, &p, "Sentez sana nasıl hitap etsin?", Some("Karşılama ekranında ve yanıtlarda kullanılır."), true, |ui| {
                field(ui, &p, &mut self.settings.user_name, "Adın", 200.0, false, false);
            });
        });
        let desc = if self.settings.enter_to_send { "Alt satır için Shift + Enter kullan." } else { "Göndermek için Ctrl/Cmd + Enter kullan." };
        section(ui, &p, "Sohbet", None, |ui| {
            row(ui, &p, "Enter ile gönder", Some(desc), false, |ui| {
                toggle(ui, &p, &mut self.settings.enter_to_send);
            });
            row(ui, &p, "Muhakemeyi açık göster", Some("Modelin düşünme adımları varsayılan olarak açık gelsin."), true, |ui| {
                toggle(ui, &p, &mut self.settings.reasoning_open);
            });
        });
    }

    fn tab_appearance(&mut self, ui: &mut Ui) {
        let p = self.pal;
        ui.label(rt("Tema", font_sb(14.0), p.fg));
        ui.add_space(2.0);
        ui.label(rt("Siyah-beyaz, gözü yormayan sade bir görünüm.", font(13.0), p.muted));
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let w = ((ui.available_width() - 24.0) / 3.0).min(180.0);
            for (mode, label) in [(ThemeMode::Light, "Açık"), (ThemeMode::Dark, "Koyu"), (ThemeMode::System, "Sistem")] {
                let (rect, resp) = ui.allocate_exact_size(vec2(w, 112.0), Sense::click());
                let resp = hand(resp);
                let active = self.settings.theme == mode;
                let prev = rect.shrink2(vec2(10.0, 10.0)).with_max_y(rect.bottom() - 34.0);
                let draw_prev = |pt: &Painter, r: Rect, pal: &Pal| {
                    pt.rect_filled(r, cr(10.0), pal.bg);
                    pt.rect_filled(Rect::from_min_size(r.min, vec2(r.width() * 0.3, r.height())), CornerRadius { nw: 10, sw: 10, ne: 0, se: 0 }, pal.side);
                    pt.rect_filled(Rect::from_min_size(r.min + vec2(r.width() * 0.4, 12.0), vec2(r.width() * 0.45, 7.0)), cr(3.0), pal.surface);
                    pt.rect_filled(Rect::from_min_size(r.min + vec2(r.width() * 0.4, 26.0), vec2(r.width() * 0.3, 7.0)), cr(3.0), pal.hover);
                    pt.rect_stroke(r, cr(10.0), Stroke::new(1.0_f32, pal.line), StrokeKind::Inside);
                };
                match mode {
                    ThemeMode::Light => draw_prev(ui.painter(), prev, &Pal::new(false)),
                    ThemeMode::Dark => draw_prev(ui.painter(), prev, &Pal::new(true)),
                    ThemeMode::System => {
                        draw_prev(ui.painter(), prev, &Pal::new(false));
                        let other = Rect::from_min_max(pos2(prev.center().x, prev.min.y), prev.max);
                        draw_prev(&ui.painter().with_clip_rect(other), prev, &Pal::new(true));
                    }
                }
                ui.painter().rect_stroke(rect, cr(16.0), Stroke::new(if active { 2.0_f32 } else { 1.0 }, if active { p.fg } else { p.line }), StrokeKind::Inside);
                ui.painter().text(pos2(rect.left() + 14.0, rect.bottom() - 18.0), Align2::LEFT_CENTER, label, font_m(13.0), p.fg);
                if active {
                    ui.painter().circle_filled(pos2(rect.right() - 18.0, rect.bottom() - 18.0), 8.0, p.ink);
                    paint_icon(ui, Rect::from_center_size(pos2(rect.right() - 18.0, rect.bottom() - 18.0), Vec2::splat(10.0)), "check", p.ink_fg);
                }
                if resp.clicked() {
                    self.settings.theme = mode;
                }
            }
        });
        ui.add_space(24.0);
        section(ui, &p, "Okunabilirlik", None, |ui| {
            row(ui, &p, "Yazı boyutu", Some("Tüm arayüzün boyutunu ayarlar."), true, |ui| {
                segmented(ui, &p, &mut self.settings.font_size, &[(FontSize::Sm, "Küçük"), (FontSize::Md, "Normal"), (FontSize::Lg, "Büyük")]);
            });
        });
    }

    fn tab_instructions(&mut self, ui: &mut Ui) {
        let p = self.pal;
        section(ui, &p, "Özel talimatlar", Some("Sentez'in her sohbette dikkate alacağı kalıcı yönergeler."), |ui| {
            ui.add_space(12.0);
            Frame::new().fill(p.bg).stroke(Stroke::new(1.0_f32, p.line)).corner_radius(cr(12.0)).inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
                ui.add(
                    TextEdit::multiline(&mut self.settings.system_prompt)
                        .frame(false)
                        .desired_rows(6)
                        .desired_width(f32::INFINITY)
                        .font(font(14.0))
                        .hint_text(rt("Örn. Kısa ve net yanıt ver. Kodları Python ile yaz.", font(14.0), Pal::alpha(p.muted, 200))),
                );
            });
            ui.add_space(6.0);
            ui.label(rt(format!("{}/2000", self.settings.system_prompt.chars().count()), font(12.0), p.muted));
            self.settings.system_prompt = self.settings.system_prompt.chars().take(2000).collect();
            ui.add_space(10.0);
        });
        section(ui, &p, "Demo modu", None, |ui| {
            row(ui, &p, "Yanıt hızı", Some("Yalnızca API anahtarı yokken üretilen demo yanıtların akış hızı."), true, |ui| {
                segmented(ui, &p, &mut self.settings.speed, &[(Speed::Slow, "Yavaş"), (Speed::Normal, "Normal"), (Speed::Fast, "Hızlı")]);
            });
        });
    }

    fn tab_usage(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let today = self.meta.usage.get(&day_key()).cloned().unwrap_or_default();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let w = (ui.available_width() - 24.0) / 3.0;
            for (label, val) in [("Yanıt (bugün)", today.msgs.to_string()), ("Token (bugün, tahmini)", (today.tokens_in + today.tokens_out).to_string()), ("Görsel (bugün)", today.images.to_string())] {
                Frame::new().stroke(Stroke::new(1.0_f32, p.line)).corner_radius(cr(16.0)).inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.set_width(w - 34.0);
                    ui.label(rt(label, font(12.0), p.muted));
                    ui.add_space(4.0);
                    ui.label(rt(val, font_sb(24.0), p.fg));
                });
            }
        });
        ui.add_space(24.0);
        ui.label(rt("Son 14 gün", font_sb(14.0), p.fg));
        ui.label(rt("Günlük tahmini token kullanımı.", font(13.0), p.muted));
        ui.add_space(12.0);
        let days: Vec<(String, u64)> = (0..14).rev().map(|n| {
            let k = day_key_ago(n);
            let v = self.meta.usage.get(&k).map(|u| u.tokens_in + u.tokens_out).unwrap_or(0);
            (k, v)
        }).collect();
        let max = days.iter().map(|d| d.1).max().unwrap_or(0).max(1);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 160.0), Sense::hover());
        let bw = rect.width() / 14.0;
        for (i, (k, v)) in days.iter().enumerate() {
            let h = (*v as f32 / max as f32) * 120.0;
            let x = rect.left() + i as f32 * bw;
            let bar = Rect::from_min_max(pos2(x + bw * 0.2, rect.top() + 130.0 - h.max(2.0)), pos2(x + bw * 0.8, rect.top() + 130.0));
            ui.painter().rect_filled(bar, cr(4.0), if *v > 0 { p.ink } else { p.hover });
            ui.painter().text(pos2(x + bw / 2.0, rect.top() + 146.0), Align2::CENTER_CENTER, &k[8..], font(11.0), p.muted);
        }
    }

    fn tab_api(&mut self, ui: &mut Ui, ctx: &Context) {
        let p = self.pal;
        let nim = self.settings.api_provider == Provider::Nvidia;
        let key = self.settings.key();
        let mut provider_changed = false;
        section(ui, &p, "Bağlantı", Some("Modeller seçili altyapıda çalışır."), |ui| {
            row(ui, &p, "Altyapı", Some("NVIDIA NIM: build.nvidia.com'dan ücretsiz anahtar al; Sentez API: kendi sunucun."), false, |ui| {
                let mut v = self.settings.api_provider;
                if segmented(ui, &p, &mut v, &[(Provider::Nvidia, "NVIDIA NIM"), (Provider::Sentez, "Sentez API")]) {
                    self.settings.api_provider = v;
                    provider_changed = true;
                }
            });
            row(ui, &p, "Durum", Some(if key.is_empty() { "Anahtar yok. Sohbetler demo (sahte) yanıtlarla çalışır." } else { "Anahtar kullanılıyor." }), false, |ui| {
                let (c, t) = if key.is_empty() { (p.muted, "Demo modu") } else { (p.fg, "Bağlı") };
                ui.label(rt(t, font_m(13.0), c));
            });
            row(ui, &p, "Uç nokta", Some(if nim { "NVIDIA NIM (OpenAI uyumlu). Masaüstü uygulaması olduğu için CORS/proxy gerekmez; istekler doğrudan gider." } else { "OpenAI uyumlu Sentez API adresi." }), true, |ui| {
                let base = crate::api::base(self.settings.api_provider);
                if button(ui, base, Some("copy"), mono(12.0), BtnStyle::outline(&p), 12.0, 32.0, true).on_hover_text("Kopyala").clicked() {
                    ctx.copy_text(base.to_string());
                }
            });
        });
        if provider_changed {
            self.refresh_models(ctx);
            self.key_test = KeyTest::Idle;
        }
        let nim_now = self.settings.api_provider == Provider::Nvidia;
        section(ui, &p, "API anahtarı", Some(if nim_now { "NVIDIA NIM anahtarı (nvapi-…). Yalnızca bu bilgisayarda saklanır." } else { "Sentez API anahtarı. Yalnızca bu bilgisayarda saklanır." }), |ui| {
            row(ui, &p, "Anahtar", None, false, |ui| {
                let show = self.show_key;
                if icon_btn_sq(ui, &p, if show { "eye" } else { "eye" }, 32.0, 16.0, 10.0, show, false).on_hover_text("Göster / gizle").clicked() {
                    self.show_key = !self.show_key;
                }
                let target = if nim_now { &mut self.settings.nim_key } else { &mut self.settings.api_key };
                field(ui, &p, target, if nim_now { "nvapi-…" } else { "sk-…" }, 260.0, !show, true);
            });
            row(ui, &p, "Anahtarı test et", Some(match &self.key_test {
                KeyTest::Idle => "Küçük bir istek göndererek anahtarın çalıştığını doğrula.",
                KeyTest::Testing => "Test ediliyor…",
                KeyTest::Ok => "Anahtar çalışıyor.",
                KeyTest::Fail(c) => error_info(c).0,
            }), true, |ui| {
                let k = self.settings.key();
                if button(ui, "Test et", None, font_m(13.0), BtnStyle::primary(&p), 16.0, 34.0, !k.is_empty() && self.key_test != KeyTest::Testing).clicked() {
                    self.key_test = KeyTest::Testing;
                    crate::api::spawn_key_test(ctx.clone(), self.tx.clone(), self.settings.api_provider, k, self.model_id());
                }
            });
        });
        let n = self.models.len();
        let status = match self.models_status {
            ModelStatus::Ok => format!("{n} model kullanılabilir"),
            ModelStatus::Error => "Model listesi alınamadı".into(),
            ModelStatus::Loading => "Modeller yükleniyor…".into(),
        };
        section(ui, &p, "Modeller", None, |ui| {
            row(ui, &p, &status, Some(&self.models.iter().map(|m| crate::models::pretty_name(&m.id)).collect::<Vec<_>>().join(", ")), true, |ui| {
                if button(ui, "Yenile", Some("refresh-cw"), font_m(13.0), BtnStyle::outline(&p), 14.0, 34.0, true).clicked() {
                    self.refresh_models(ctx);
                }
            });
        });
    }

    fn tab_data(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let n = self.convs.len();
        let msgs: usize = self.convs.iter().map(|c| c.messages.len()).sum();
        let dir = data_dir();
        section(ui, &p, "Depolama", None, |ui| {
            row(ui, &p, &format!("{n} sohbet · {msgs} mesaj"), Some("Veriler yalnızca bu bilgisayarda, JSON dosyaları olarak saklanır."), false, |_| {});
            row(ui, &p, "Klasör", Some(&dir.to_string_lossy()), true, |ui| {
                if button(ui, "Kopyala", Some("copy"), font_m(13.0), BtnStyle::outline(&p), 14.0, 34.0, true).clicked() {
                    ui.ctx().copy_text(dir.to_string_lossy().to_string());
                }
            });
        });
        section(ui, &p, "Yönet", None, |ui| {
            row(ui, &p, "Sohbetleri dışa aktar", Some("Tüm sohbetlerini JSON dosyası olarak indir."), false, |ui| {
                if button(ui, "Dışa aktar", Some("download"), font_m(13.0), BtnStyle::outline(&p), 14.0, 34.0, n > 0).clicked() {
                    App::save_as("sentez-sohbetler.json".into(), serde_json::to_vec_pretty(&self.convs).unwrap_or_default());
                }
            });
            row(ui, &p, "Tüm sohbetleri sil", Some("Bu işlem geri alınamaz."), true, |ui| {
                if self.confirm_delete_all {
                    if button(ui, "Evet, sil", None, font_m(13.0), BtnStyle::danger(&p), 14.0, 34.0, true).clicked() {
                        self.delete_all();
                        self.confirm_delete_all = false;
                    }
                    if button(ui, "Vazgeç", None, font_m(13.0), BtnStyle::ghost(&p), 14.0, 34.0, true).clicked() {
                        self.confirm_delete_all = false;
                    }
                } else if button(ui, "Hepsini sil", Some("trash-2"), font_m(13.0), BtnStyle::danger(&p), 14.0, 34.0, n > 0).clicked() {
                    self.confirm_delete_all = true;
                }
            });
        });
    }

    fn tab_about(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let shortcuts = [("Sohbetlerde ara", vec!["Ctrl", "K"]), ("Mesajı gönder", vec!["Enter"]), ("Alt satıra geç", vec!["Shift", "Enter"]), ("Pencereyi kapat", vec!["Esc"])];
        section(ui, &p, "Klavye kısayolları", None, |ui| {
            let n = shortcuts.len();
            for (i, (l, keys)) in shortcuts.iter().enumerate() {
                row(ui, &p, l, None, i == n - 1, |ui| {
                    for k in keys.iter().rev() {
                        let w = text_size(ui, k, font_m(12.0)).x + 16.0;
                        let (r, _) = ui.allocate_exact_size(vec2(w, 24.0), Sense::hover());
                        ui.painter().rect_filled(r, cr(6.0), p.surface);
                        ui.painter().rect_stroke(r, cr(6.0), Stroke::new(1.0_f32, p.line), StrokeKind::Inside);
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, k, font_m(12.0), p.fg);
                    }
                });
            }
        });
        section(ui, &p, "Hakkında", None, |ui| {
            row(ui, &p, "Sentez", Some("Sade, ferah (siyah-beyaz) bir yapay zeka sohbet arayüzü. Bu sürüm tamamen Rust + egui ile yazıldı: HTML, WebView ya da tarayıcı motoru yok."), false, |ui| {
                ui.label(rt(format!("v{}", env!("CARGO_PKG_VERSION")), font_m(13.0), p.muted));
            });
            row(ui, &p, "Kaynak kod", Some("github.com/AntiPedro/Sentez-site"), true, |ui| {
                if button(ui, "Aç", Some("external-link"), font_m(13.0), BtnStyle::outline(&p), 14.0, 34.0, true).clicked() {
                    ui.ctx().open_url(OpenUrl::new_tab("https://github.com/AntiPedro/Sentez-site"));
                }
            });
        });
    }

    /* ───────────── arama ───────────── */

    pub fn draw_search(&mut self, ctx: &Context) {
        if !self.search_open {
            return;
        }
        let p = self.pal;
        let screen = ctx.screen_rect();
        let out_click = backdrop(ctx, "search_bd");
        let w = (screen.width() - 32.0).min(640.0);
        let pos = pos2(screen.center().x - w / 2.0, screen.top() + screen.height() * 0.12);
        let term = lower_tr(self.search_q.trim());
        // sonuçlar
        struct Hit {
            id: String,
            title: String,
            snippet: String,
            pinned: bool,
            folder: Option<String>,
            ts: i64,
        }
        let mut hits: Vec<Hit> = vec![];
        let mut convs: Vec<&Conversation> = self.convs.iter().collect();
        convs.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        for c in convs {
            let ok = match self.search_filter.as_str() {
                "all" => true,
                "pinned" => c.pinned,
                f => c.folder_id.as_deref() == Some(f),
            };
            if !ok {
                continue;
            }
            let title_hit = term.is_empty() || lower_tr(&c.title).contains(&term);
            let mut snippet = String::new();
            let mut msg_hit = false;
            if !term.is_empty() {
                for m in &c.messages {
                    let low = lower_tr(&m.content);
                    if let Some(bi) = low.find(&term) {
                        msg_hit = true;
                        let ci = low[..bi].chars().count();
                        let chars: Vec<char> = m.content.chars().collect();
                        let start = ci.saturating_sub(30);
                        let end = (ci + 90).min(chars.len());
                        snippet = format!("{}{}", if start > 0 { "…" } else { "" }, chars[start..end].iter().collect::<String>().replace('\n', " "));
                        break;
                    }
                }
            }
            if title_hit || msg_hit {
                hits.push(Hit { id: c.id.clone(), title: c.title.clone(), snippet, pinned: c.pinned, folder: c.folder_id.clone(), ts: c.updated_at });
            }
            if hits.len() >= 50 {
                break;
            }
        }
        // klavye
        let down = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown));
        let up = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp));
        if down {
            self.search_cursor = (self.search_cursor + 1).min(hits.len().saturating_sub(1));
        }
        if up {
            self.search_cursor = self.search_cursor.saturating_sub(1);
        }
        let mut pick: Option<String> = None;
        if ctx.input(|i| i.key_pressed(Key::Enter)) {
            pick = hits.get(self.search_cursor).map(|h| h.id.clone());
        }
        let mut close = false;
        let folders = self.meta.folders.clone();
        let has_pinned = self.convs.iter().any(|c| c.pinned);
        Area::new(Id::new("search_modal")).order(Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
            Frame::new().fill(p.panel).stroke(Stroke::new(1.0_f32, p.line)).corner_radius(cr(24.0)).shadow(ctx.style().visuals.window_shadow).show(ui, |ui| {
                ui.set_width(w);
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.allocate_ui_with_layout(vec2(w, 56.0), Layout::left_to_right(Align::Center), |ui| {
                    ui.add_space(20.0);
                    icon(ui, "search", 18.0, p.muted);
                    ui.add_space(12.0);
                    let r = ui.add(TextEdit::singleline(&mut self.search_q).frame(false).desired_width(w - 120.0).font(font(15.0)).hint_text(rt("Sohbetlerde ve mesajlarda ara…", font(15.0), p.muted)));
                    r.request_focus();
                    if r.changed() {
                        self.search_cursor = 0;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(14.0);
                        if icon_btn(ui, &p, "x", 32.0, 16.0, false, p.surface).clicked() {
                            close = true;
                        }
                    });
                });
                hline(ui, p.line);
                if has_pinned || !folders.is_empty() {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                        let mut chips: Vec<(String, String)> = vec![("all".into(), "Tümü".into())];
                        if has_pinned {
                            chips.push(("pinned".into(), "Sabitlenenler".into()));
                        }
                        for f in &folders {
                            chips.push((f.id.clone(), f.name.clone()));
                        }
                        for (id, label) in chips {
                            let tw = text_size(ui, &label, font(12.0)).x;
                            let (r, resp) = ui.allocate_exact_size(vec2(tw + 24.0, 26.0), Sense::click());
                            let on = self.search_filter == id;
                            ui.painter().rect_filled(r, cr(13.0), if on { p.ink } else { p.surface });
                            if !on {
                                ui.painter().rect_stroke(r, cr(13.0), Stroke::new(1.0_f32, p.line), StrokeKind::Inside);
                            }
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, &label, font(12.0), if on { p.ink_fg } else { p.muted });
                            if hand(resp).clicked() {
                                self.search_filter = id;
                                self.search_cursor = 0;
                            }
                        }
                    });
                    ui.add_space(8.0);
                    hline(ui, p.line);
                }
                ScrollArea::vertical().id_salt("search_scroll").max_height((screen.height() * 0.5).min(420.0)).auto_shrink([false, true]).show(ui, |ui| {
                    ui.add_space(8.0);
                    if hits.is_empty() {
                        ui.add_space(24.0);
                        ui.vertical_centered(|ui| {
                            ui.label(rt(if self.convs.is_empty() { "Henüz kayıtlı sohbet yok." } else { "Sonuç bulunamadı." }, font(14.0), p.muted));
                        });
                        ui.add_space(32.0);
                    }
                    for (i, h) in hits.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.add_space(8.0);
                            let rw = w - 16.0;
                            let (rect, resp) = ui.allocate_exact_size(vec2(rw, if h.snippet.is_empty() { 42.0 } else { 56.0 }), Sense::click());
                            let resp = hand(resp);
                            if resp.hovered() {
                                self.search_cursor = i;
                            }
                            if i == self.search_cursor {
                                ui.painter().rect_filled(rect, cr(16.0), p.surface);
                            }
                            paint_icon(ui, Rect::from_center_size(pos2(rect.left() + 24.0, rect.top() + 21.0), Vec2::splat(16.0)), "message-square", p.muted);
                            let mut x = rect.left() + 44.0;
                            if h.pinned {
                                paint_icon(ui, Rect::from_center_size(pos2(x + 5.0, rect.top() + 21.0), Vec2::splat(11.0)), "pin", p.muted);
                                x += 16.0;
                            }
                            let meta = format!("{}{}", h.folder.as_ref().and_then(|f| folders.iter().find(|x| &x.id == f)).map(|f| format!("{} · ", f.name)).unwrap_or_default(), group_label(h.ts));
                            let mw = text_size(ui, &meta, font(11.0)).x;
                            let t = crate::view_sidebar::ellipsize(ui, &h.title, font_m(14.0), rect.right() - x - mw - 28.0);
                            ui.painter().text(pos2(x, rect.top() + 21.0), Align2::LEFT_CENTER, t, font_m(14.0), p.fg);
                            ui.painter().text(pos2(rect.right() - 14.0, rect.top() + 21.0), Align2::RIGHT_CENTER, meta, font(11.0), p.muted);
                            if !h.snippet.is_empty() {
                                let s = crate::view_sidebar::ellipsize(ui, &h.snippet, font(12.0), rw - 70.0);
                                ui.painter().text(pos2(rect.left() + 44.0, rect.top() + 40.0), Align2::LEFT_CENTER, s, font(12.0), p.muted);
                            }
                            if resp.clicked() {
                                pick = Some(h.id.clone());
                            }
                        });
                    }
                    ui.add_space(8.0);
                });
            });
        });
        if let Some(id) = pick {
            self.select(&id);
            self.search_open = false;
        } else if close || out_click || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.search_open = false;
        }
    }
}
