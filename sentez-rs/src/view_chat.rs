//! Ana alan: üst çubuk, karşılama ekranı, mesajlar, composer, model seçici ve çaba kadranı.
use crate::api::error_info;
use crate::app::*;
use crate::codeblocks::extract_code_blocks;
use crate::markdown;
use crate::model::*;
use crate::models::{pretty_name, ApiModel};
use crate::theme::*;
use crate::ui::*;
use base64::Engine;
use egui::*;

enum MA {
    Edit(String, String),
    Regen(String),
    Retry(String),
    Branch(String, usize),
    Open(String, usize),
    Copy(String, String),
    StartEdit(String, String),
    CancelEdit,
    Url(String),
}

const TEXT_SUGGESTIONS: [(&str, &str); 4] = [
    ("Merhaba, kimsin sen?", "message-circle"),
    ("Python ile fibonacci fonksiyonu yaz", "code-xml"),
    ("Öğrenmek için en iyi yöntemler neler?", "book-open"),
    ("React ile bir sayaç bileşeni yap", "square-code"),
];
const IMAGE_SUGGESTIONS: [&str; 4] = [
    "Sakin bir göl kenarında gün batımı",
    "Minimalist siyah beyaz dağ manzarası",
    "Pastel renklerde soyut dalgalar",
    "Yağmurlu bir şehirde neon ışıklar",
];

pub fn column<R>(ui: &mut Ui, max_w: f32, pad: f32, f: impl FnOnce(&mut Ui) -> R) -> R {
    let avail = ui.available_width();
    let w = (avail - pad * 2.0).min(max_w).max(120.0);
    let x = ui.max_rect().left() + (avail - w) / 2.0;
    let rect = Rect::from_min_size(pos2(x, ui.cursor().top()), vec2(w, ui.available_height().max(10.0)));
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(Layout::top_down(Align::Min)));
    child.set_clip_rect(ui.clip_rect());
    let r = f(&mut child);
    ui.allocate_rect(Rect::from_min_max(pos2(ui.max_rect().left(), child.min_rect().top()), pos2(ui.max_rect().right(), child.min_rect().bottom())), Sense::hover());
    r
}

fn image_uri(src: &str, key: &str) -> Option<(String, Option<Vec<u8>>)> {
    if let Some(rest) = src.strip_prefix("data:") {
        let (meta, b64) = rest.split_once(',')?;
        let ext = if meta.contains("svg") { "svg" } else { "img" };
        let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim()).ok()?;
        return Some((format!("bytes://{key}.{ext}"), Some(bytes)));
    }
    Some((src.to_string(), None))
}

fn show_image(ui: &mut Ui, src: &str, key: &str, size: Vec2, radius: f32) {
    if let Some((uri, bytes)) = image_uri(src, key) {
        let img = match bytes {
            Some(b) => Image::from_bytes(uri, b),
            None => Image::from_uri(uri),
        };
        ui.add(img.fit_to_exact_size(size).corner_radius(cr(radius)));
    }
}

impl App {
    /* ───────────── ana düzen ───────────── */

    pub fn draw_main(&mut self, ctx: &Context) {
        let p = self.pal;
        let empty = self.active_conv().map(|c| c.messages.is_empty()).unwrap_or(true);
        if !empty {
            TopBottomPanel::bottom("composer_panel")
                .show_separator_line(false)
                .frame(Frame::new().fill(p.bg).inner_margin(Margin { left: 0, right: 0, top: 6, bottom: 12 }))
                .show(ctx, |ui| {
                    column(ui, 768.0, 24.0, |ui| {
                        self.draw_composer(ui, ctx);
                        ui.add_space(8.0);
                        self.footnote(ui, ctx);
                    });
                });
        }
        CentralPanel::default().frame(Frame::new().fill(p.bg)).show(ctx, |ui| {
            self.header(ui, ctx);
            if empty {
                self.empty_state(ui, ctx);
            } else {
                self.draw_messages(ui, ctx);
            }
        });
    }

    fn header(&mut self, ui: &mut Ui, ctx: &Context) {
        let p = self.pal;
        let w = ui.available_width();
        ui.allocate_ui_with_layout(vec2(w, 64.0), Layout::left_to_right(Align::Center), |ui| {
            ui.add_space(20.0);
            if !self.meta.sidebar_open {
                if icon_btn(ui, &p, "panel-left", 40.0, 19.0, false, p.surface).on_hover_text("Kenar çubuğu").clicked() {
                    self.meta.sidebar_open = true;
                }
                ui.add_space(4.0);
                ui.label(rt("Sentez", font_sb(16.0), p.fg));
                ui.add_space(8.0);
            }
            if let Some(c) = self.active_conv() {
                let t = crate::view_sidebar::ellipsize(ui, &c.title, font(14.0), (w - 420.0).max(80.0));
                ui.label(rt(t, font(14.0), p.muted));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(20.0);
                if !self.meta.sidebar_open && icon_btn(ui, &p, "settings", 40.0, 18.0, false, p.surface).on_hover_text("Ayarlar").clicked() {
                    self.settings_open = true;
                }
                if self.active_conv().map(|c| !c.messages.is_empty()).unwrap_or(false) {
                    let r = icon_btn(ui, &p, "download", 40.0, 18.0, self.export_menu, p.surface);
                    if r.clone().on_hover_text("Sohbeti indir").clicked() {
                        self.export_menu = !self.export_menu;
                    }
                    ctx.data_mut(|d| d.insert_temp(Id::new("export_trig"), r.rect));
                    let on = self.panel.is_some() || self.meta.panel_on;
                    if icon_btn(ui, &p, "panel-right", 40.0, 18.0, on, p.surface).on_hover_text("Kod paneli").clicked() {
                        self.toggle_panel();
                    }
                }
            });
        });
        self.export_popup(ctx);
    }

    pub fn toggle_panel(&mut self) {
        if self.panel.is_some() || self.meta.panel_on {
            if let Some((id, _)) = self.panel.take() {
                self.panel_dismissed.insert(id);
            }
            self.meta.panel_on = false;
        } else {
            self.meta.panel_on = true;
            if let Some(c) = self.active_conv() {
                for m in c.messages.iter().rev() {
                    if m.role == Role::Assistant && !extract_code_blocks(&m.content).is_empty() {
                        let id = m.id.clone();
                        self.panel_dismissed.remove(&id);
                        self.panel = Some((id, 0));
                        break;
                    }
                }
            }
        }
    }

    fn export_popup(&mut self, ctx: &Context) {
        if !self.export_menu {
            return;
        }
        let Some(trig) = ctx.data(|d| d.get_temp::<Rect>(Id::new("export_trig"))) else { return };
        let Some(conv) = self.active_conv().cloned() else { return };
        let p = self.pal;
        let mut close = false;
        let resp = popup_area(ctx, Id::new("export_menu"), pos2(trig.right(), trig.bottom() + 8.0), Align2::RIGHT_TOP, 208.0, &p, 16.0, |ui| {
            let base: String = {
                let b: String = conv.title.chars().filter(|c| !"\\/:*?\"<>|…".contains(*c)).collect();
                if b.trim().is_empty() { "sohbet".into() } else { b.trim().to_string() }
            };
            let md = || {
                let body = conv.messages.iter().map(|m| format!("## {}\n\n{}", if m.role == Role::User { "Sen" } else { "Sentez" }, m.content)).collect::<Vec<_>>().join("\n\n");
                format!("# {}\n\n{}\n", conv.title, body)
            };
            if menu_item(ui, &p, None, "Markdown (.md)", false, false, None).clicked() {
                App::save_as(format!("{base}.md"), md().into_bytes());
                close = true;
            }
            if menu_item(ui, &p, None, "JSON (.json)", false, false, None).clicked() {
                let v = serde_json::json!({
                    "title": conv.title,
                    "messages": conv.messages.iter().map(|m| serde_json::json!({"role": m.role, "content": m.content, "model": m.model, "createdAt": m.created_at})).collect::<Vec<_>>()
                });
                App::save_as(format!("{base}.json"), serde_json::to_vec_pretty(&v).unwrap_or_default());
                close = true;
            }
            if menu_item(ui, &p, None, "Düz metin (.txt)", false, false, None).clicked() {
                let t = conv.messages.iter().map(|m| format!("{}:\n{}", if m.role == Role::User { "Sen" } else { "Sentez" }, m.content)).collect::<Vec<_>>().join("\n\n");
                App::save_as(format!("{base}.txt"), t.into_bytes());
                close = true;
            }
        });
        if close || clicked_outside(ctx, &[resp.rect, trig]) || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.export_menu = false;
        }
    }

    /* ───────────── karşılama ───────────── */

    fn empty_state(&mut self, ui: &mut Ui, ctx: &Context) {
        let p = self.pal;
        let is_image = self.is_image();
        let top = ((ui.available_height() - 400.0) / 2.0).max(8.0);
        ScrollArea::vertical().id_salt("empty_scroll").auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(top);
            column(ui, 768.0, 16.0, |ui| {
                let name = self.settings.user_name.trim().to_string();
                ui.vertical_centered(|ui| {
                    let g = if name.is_empty() { greeting().to_string() } else { format!("{}, {}", greeting(), name) };
                    ui.label(rt(g, font_sb(34.0), p.fg));
                    ui.add_space(8.0);
                    let sub = if is_image { format!("{} ile hayal ettiğin görseli anlat.", pretty_name(&self.model_id())) } else { "Bugün sana nasıl yardımcı olabilirim?".to_string() };
                    ui.label(rt(sub, font(16.0), p.muted));
                });
                ui.add_space(32.0);
                self.draw_composer(ui, ctx);
                ui.add_space(20.0);
                let w = ui.available_width();
                let cw = (w - 8.0) / 2.0;
                let mut send: Option<String> = None;
                let items: Vec<(String, &str)> = if is_image {
                    IMAGE_SUGGESTIONS.iter().map(|s| (s.to_string(), "image")).collect()
                } else {
                    TEXT_SUGGESTIONS.iter().map(|(s, i)| (s.to_string(), *i)).collect()
                };
                for row in items.chunks(2) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                        for (s, ic) in row {
                            let (rect, resp) = ui.allocate_exact_size(vec2(cw, 46.0), Sense::click());
                            let resp = hand(resp);
                            if resp.hovered() {
                                ui.painter().rect_filled(rect, cr(16.0), p.surface);
                            }
                            ui.painter().rect_stroke(rect, cr(16.0), Stroke::new(1.0_f32, p.line), StrokeKind::Inside);
                            paint_icon(ui, Rect::from_center_size(pos2(rect.left() + 24.0, rect.center().y), Vec2::splat(16.0)), ic, p.muted);
                            let t = crate::view_sidebar::ellipsize(ui, s, font(14.0), cw - 64.0);
                            ui.painter().text(pos2(rect.left() + 44.0, rect.center().y), Align2::LEFT_CENTER, t, font(14.0), p.fg);
                            if resp.clicked() {
                                send = Some(s.clone());
                            }
                        }
                    });
                    ui.add_space(8.0);
                }
                if let Some(s) = send {
                    self.send(ctx, s, vec![]);
                }
                ui.add_space(8.0);
                self.footnote(ui, ctx);
            });
        });
    }

    fn footnote(&mut self, ui: &mut Ui, ctx: &Context) {
        let p = self.pal;
        let live = self.live();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 2.0);
            let w = ui.available_width();
            let _ = w;
            ui.label(rt(if live { "Sentez hata yapabilir. Önemli bilgileri kontrol et." } else { "Demo modu: sahte yanıtlar üretiliyor." }, font(11.0), p.muted));
            if !live {
                if hand(ui.add(Label::new(rt("API anahtarı ekle", font(11.0), p.muted).underline()).sense(Sense::click()))).clicked() {
                    self.settings_open = true;
                    self.settings_tab = SettingsTab::Api;
                }
            }
            ui.label(rt("·", font(11.0), p.muted));
            if hand(ui.add(Label::new(rt("Hata bildir", font(11.0), p.muted).underline()).sense(Sense::click()))).clicked() {
                ctx.open_url(OpenUrl::new_tab("https://github.com/AntiPedro/Sentez-site/issues/new?title=Hata%20bildirimi"));
            }
        });
    }

    /* ───────────── mesajlar ───────────── */

    fn draw_messages(&mut self, ui: &mut Ui, ctx: &Context) {
        let p = self.pal;
        let now = ctx.input(|i| i.time);
        if self.copied.as_ref().map(|c| c.1 < now).unwrap_or(false) {
            self.copied = None;
        }
        let jump = std::mem::take(&mut self.jump_bottom);
        let mut acts: Vec<MA> = vec![];
        let mut show_jump = false;
        let scroll_rect;
        {
            let App { convs, active, edit, copied, panel, settings, streams, .. } = self;
            let Some(conv) = active.as_ref().and_then(|id| convs.iter().find(|c| &c.id == id)) else { return };
            let busy = streams.contains_key(&conv.id);
            let panel_active = panel.clone();
            let mut area = ScrollArea::vertical().id_salt(("msgs", &conv.id)).auto_shrink([false, false]).stick_to_bottom(true);
            if jump {
                area = area.vertical_scroll_offset(f32::MAX);
            }
            scroll_rect = ui.available_rect_before_wrap();
            let out = area.show(ui, |ui| {
                column(ui, 768.0, 24.0, |ui| {
                    ui.add_space(16.0);
                    for (i, m) in conv.messages.iter().enumerate() {
                        let key = if i == 0 { "root".to_string() } else { conv.messages[i - 1].id.clone() };
                        let branch = conv.forks.get(&key).filter(|f| f.variants.len() > 1).map(|f| (key.clone(), f.current, f.variants.len()));
                        if m.role == Role::User {
                            user_msg(ui, ctx, &p, m, branch, edit, copied, busy, &mut acts);
                        } else {
                            assistant_msg(ui, ctx, &p, settings, m, branch, copied, busy, &panel_active, i == conv.messages.len() - 1, &mut acts);
                        }
                        ui.add_space(32.0);
                    }
                    ui.add_space(24.0);
                });
            });
            let max = (out.content_size.y - out.inner_rect.height()).max(0.0);
            show_jump = max - out.state.offset.y > 80.0;
        }
        // En alta in düğmesi
        if show_jump {
            let pos = pos2(scroll_rect.center().x, scroll_rect.bottom() - 28.0);
            let r = Area::new(Id::new("jump_btn")).order(Order::Foreground).fixed_pos(pos).pivot(Align2::CENTER_CENTER).show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
                ui.painter().circle_filled(rect.center(), 18.0, p.bg);
                ui.painter().circle_stroke(rect.center(), 18.0, Stroke::new(1.0_f32, p.line));
                paint_icon(ui, Rect::from_center_size(rect.center(), Vec2::splat(16.0)), "arrow-down", p.fg);
                hand(resp)
            });
            if r.inner.clicked() {
                self.jump_bottom = true;
            }
        }
        self.apply_msg_acts(ctx, acts);
        self.auto_open_panel();
    }

    fn apply_msg_acts(&mut self, ctx: &Context, acts: Vec<MA>) {
        for a in acts {
            match a {
                MA::Edit(id, t) => {
                    self.edit = None;
                    self.edit_and_resend(ctx, &id, t);
                }
                MA::Regen(id) => self.regenerate(ctx, &id),
                MA::Retry(id) => {
                    if let Some(cid) = self.active.clone() {
                        if let Some(c) = self.conv_mut(&cid) {
                            if let Some(pos) = c.messages.iter().position(|m| m.id == id) {
                                c.messages.truncate(pos);
                            }
                        }
                        self.generate(ctx, &cid);
                    }
                }
                MA::Branch(k, i) => self.switch_branch(&k, i),
                MA::Open(mid, idx) => {
                    self.panel_dismissed.remove(&mid);
                    self.panel = Some((mid, idx));
                    self.meta.panel_on = true;
                    self.panel_tab_files = false;
                }
                MA::Copy(id, t) => self.copy(ctx, &id, &t),
                MA::StartEdit(id, t) => self.edit = Some((id, t)),
                MA::CancelEdit => self.edit = None,
                MA::Url(u) => ctx.open_url(OpenUrl::new_tab(u)),
            }
        }
    }

    /* ───────────── composer ───────────── */

    pub fn draw_composer(&mut self, ui: &mut Ui, ctx: &Context) {
        let p = self.pal;
        let is_image = self.is_image();
        let streaming = self.active_streaming();
        let now = ctx.input(|i| i.time);
        if self.notice.as_ref().map(|n| n.1 < now).unwrap_or(false) {
            self.notice = None;
        }
        let mut do_send = false;
        let mut do_stop = false;
        let dragging = ctx.input(|i| !i.raw.hovered_files.is_empty());

        let frame = Frame::new().fill(p.panel).stroke(Stroke::new(1.0_f32, p.line)).corner_radius(cr(24.0)).inner_margin(Margin::same(8));
        let fr = frame.show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
            if let Some((code, _)) = self.notice.clone() {
                let (t, d, _) = error_info(&code);
                ui.horizontal_top(|ui| {
                    ui.add_space(8.0);
                    icon(ui, "circle-alert", 15.0, p.red);
                    ui.add(Label::new(RichText::new(format!("{t}. ")).font(font_m(13.0)).color(p.red)).wrap());
                });
                ui.horizontal(|ui| {
                    ui.add_space(31.0);
                    ui.add(Label::new(rt(d, font(13.0), p.muted)).wrap());
                });
            }
            if !self.files.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.add_space(4.0);
                    let mut remove = None;
                    for f in &self.files {
                        let (rect, resp) = ui.allocate_exact_size(vec2(210.0, 48.0), Sense::hover());
                        ui.painter().rect_filled(rect, cr(16.0), p.bg);
                        ui.painter().rect_stroke(rect, cr(16.0), Stroke::new(1.0_f32, p.line), StrokeKind::Inside);
                        let ir = Rect::from_min_size(rect.min + vec2(6.0, 6.0), Vec2::splat(36.0));
                        if let (Some(d), true) = (&f.data_url, f.mime.starts_with("image/")) {
                            let mut c = ui.new_child(UiBuilder::new().max_rect(ir));
                            show_image(&mut c, d, &format!("att-{}", f.id), Vec2::splat(36.0), 12.0);
                        } else {
                            ui.painter().rect_filled(ir, cr(12.0), p.surface);
                            paint_icon(ui, Rect::from_center_size(ir.center(), Vec2::splat(16.0)), "file-text", p.fg);
                        }
                        let nm = crate::view_sidebar::ellipsize(ui, &f.name, font_m(12.0), 130.0);
                        ui.painter().text(pos2(ir.right() + 8.0, rect.center().y - 8.0), Align2::LEFT_CENTER, nm, font_m(12.0), p.fg);
                        let sub = format!("{}{}", format_size(f.size), if f.text.is_some() { if f.truncated { " · okundu (kısmen)" } else { " · okundu" } } else { "" });
                        ui.painter().text(pos2(ir.right() + 8.0, rect.center().y + 8.0), Align2::LEFT_CENTER, sub, font(11.0), p.muted);
                        if ui.rect_contains_pointer(rect.expand(6.0)) || resp.hovered() {
                            let xr = Rect::from_center_size(rect.right_top() + vec2(-4.0, 4.0), Vec2::splat(20.0));
                            ui.painter().circle_filled(xr.center(), 10.0, p.ink);
                            paint_icon(ui, Rect::from_center_size(xr.center(), Vec2::splat(11.0)), "x", p.ink_fg);
                            if hand(ui.interact(xr, ui.id().with(("rm", &f.id)), Sense::click())).clicked() {
                                remove = Some(f.id.clone());
                            }
                        }
                    }
                    if let Some(id) = remove {
                        self.files.retain(|f| f.id != id);
                    }
                });
            }

            // Metin alanı
            let tid = Id::new("composer_input");
            let focused = ctx.memory(|m| m.has_focus(tid));
            let can_send = (!self.input.trim().is_empty() || !self.files.is_empty()) && !streaming;
            if focused {
                let sent = if self.settings.enter_to_send {
                    ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
                } else {
                    ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter))
                };
                if sent && can_send {
                    do_send = true;
                }
            }
            ScrollArea::vertical().id_salt("composer_scroll").max_height(220.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.add(
                    TextEdit::multiline(&mut self.input)
                        .id(tid)
                        .frame(false)
                        .desired_rows(1)
                        .desired_width(f32::INFINITY)
                        .margin(Margin::symmetric(12, 8))
                        .lock_focus(true)
                        .font(font(15.0))
                        .hint_text(rt(if is_image { "Oluşturmak istediğin görseli anlat…" } else { "Bir mesaj yaz…" }, font(15.0), Pal::alpha(p.muted, 205))),
                );
            });
            if self.focus_input {
                ctx.memory_mut(|m| m.request_focus(tid));
                self.focus_input = false;
            }

            ui.add_space(2.0);
            let (lr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
            ui.painter().rect_filled(lr.shrink2(vec2(4.0, 0.0)), 0.0, Pal::alpha(p.line, 150));
            ui.add_space(2.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                ui.add_space(4.0);
                let plus = icon_btn(ui, &p, "plus", 36.0, 19.0, self.plus_menu, p.hover);
                ctx.data_mut(|d| d.insert_temp(Id::new("plus_trig"), plus.rect));
                if plus.on_hover_text("Ekle").clicked() {
                    self.plus_menu = !self.plus_menu;
                }
                if self.meta.web_search && !is_image {
                    if chip(ui, &p, "globe", "Web").on_hover_text("Web aramasını kapat").clicked() {
                        self.meta.web_search = false;
                    }
                }
                if is_image && chip(ui, &p, "image-plus", "Görsel oluştur").on_hover_text("Görsel modunu kapat").clicked() {
                    self.set_image_mode(false);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(2.0);
                    // Gönder / durdur
                    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(36.0), if streaming || can_send { Sense::click() } else { Sense::hover() });
                    let op = if streaming || can_send { 1.0 } else { 0.35 };
                    let bg = if resp.hovered() && (streaming || can_send) { Pal::alpha(p.ink, 225) } else { p.ink };
                    ui.painter().circle_filled(rect.center(), 18.0, bg.gamma_multiply(op));
                    if streaming {
                        ui.painter().rect_filled(Rect::from_center_size(rect.center(), Vec2::splat(12.0)), cr(2.0), p.ink_fg);
                        if hand(resp).on_hover_text("Durdur").clicked() {
                            do_stop = true;
                        }
                    } else {
                        paint_icon(ui, Rect::from_center_size(rect.center(), Vec2::splat(18.0)), "arrow-up", p.ink_fg.gamma_multiply(op));
                        if can_send && hand(resp).on_hover_text("Gönder").clicked() {
                            do_send = true;
                        }
                    }
                    // Model seçici
                    let sel = self.model_id();
                    let eff = if is_image { String::new() } else { self.meta.effort.label().to_string() };
                    let name = pretty_name(&sel);
                    let nw = text_size(ui, &name, font_m(13.0)).x;
                    let ew = if eff.is_empty() { 0.0 } else { text_size(ui, &eff, font(13.0)).x + 6.0 };
                    let w = 14.0 + nw + ew + 6.0 + 14.0 + 14.0;
                    let (rect, resp) = ui.allocate_exact_size(vec2(w, 36.0), Sense::click());
                    let resp = hand(resp);
                    ui.painter().rect_filled(rect, cr(18.0), if resp.hovered() || self.model_menu { p.hover } else { p.bg });
                    ui.painter().rect_stroke(rect, cr(18.0), Stroke::new(1.0_f32, p.line), StrokeKind::Inside);
                    let mut x = rect.left() + 14.0;
                    ui.painter().text(pos2(x, rect.center().y), Align2::LEFT_CENTER, &name, font_m(13.0), p.fg);
                    x += nw + 6.0;
                    if !eff.is_empty() {
                        ui.painter().text(pos2(x, rect.center().y), Align2::LEFT_CENTER, &eff, font(13.0), p.muted);
                        x += ew;
                    }
                    paint_icon(ui, Rect::from_center_size(pos2(x + 7.0, rect.center().y), Vec2::splat(14.0)), if self.model_menu { "chevron-up" } else { "chevron-down" }, p.muted);
                    ctx.data_mut(|d| d.insert_temp(Id::new("model_trig"), rect));
                    if resp.clicked() {
                        self.model_menu = !self.model_menu;
                        self.model_sub = None;
                    }
                });
            });
        });
        if dragging {
            let r = fr.response.rect;
            ui.painter().rect_filled(r, cr(24.0), Pal::alpha(p.panel, 225));
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "Dosyaları buraya bırak", font_m(14.0), p.muted);
        }

        if do_stop {
            self.stop();
        }
        if do_send {
            let t = std::mem::take(&mut self.input);
            let f = std::mem::take(&mut self.files);
            self.send(ctx, t, f);
            self.focus_input = true;
        }
        self.plus_popup(ctx);
        self.model_popup(ctx);
    }

    fn plus_popup(&mut self, ctx: &Context) {
        if !self.plus_menu {
            return;
        }
        let Some(trig) = ctx.data(|d| d.get_temp::<Rect>(Id::new("plus_trig"))) else { return };
        let p = self.pal;
        let is_image = self.is_image();
        let up = trig.top() > 220.0;
        let (pos, pivot) = if up { (pos2(trig.left(), trig.top() - 8.0), Align2::LEFT_BOTTOM) } else { (pos2(trig.left(), trig.bottom() + 8.0), Align2::LEFT_TOP) };
        let mut close = false;
        let full = self.files.len() >= 5;
        let can_img = self.image_model().is_some();
        let resp = popup_area(ctx, Id::new("plus_menu"), pos, pivot, 240.0, &p, 16.0, |ui| {
            ui.add_enabled_ui(!full, |ui| {
                if menu_item(ui, &p, Some("paperclip"), "Dosya yükle", false, false, None).clicked() {
                    self.pick_files(ctx, false);
                    close = true;
                }
                if menu_item(ui, &p, Some("image"), "Fotoğraf yükle", false, false, None).clicked() {
                    self.pick_files(ctx, true);
                    close = true;
                }
            });
            if !is_image && menu_item(ui, &p, Some("globe"), "Web'de ara", self.meta.web_search, false, if self.meta.web_search { Some("dot") } else { None }).clicked() {
                self.meta.web_search = !self.meta.web_search;
                close = true;
            }
            if can_img && menu_item(ui, &p, Some("sparkles"), "Görsel oluştur", is_image, false, if is_image { Some("dot") } else { None }).clicked() {
                self.set_image_mode(!is_image);
                close = true;
            }
        });
        if close || clicked_outside(ctx, &[resp.rect, trig]) || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.plus_menu = false;
            self.focus_input = true;
        }
    }

    fn model_popup(&mut self, ctx: &Context) {
        if !self.model_menu {
            return;
        }
        let Some(trig) = ctx.data(|d| d.get_temp::<Rect>(Id::new("model_trig"))) else { return };
        let p = self.pal;
        let up = trig.top() > 300.0;
        let (pos, pivot) = if up { (pos2(trig.right(), trig.top() - 8.0), Align2::RIGHT_BOTTOM) } else { (pos2(trig.right(), trig.bottom() + 8.0), Align2::RIGHT_TOP) };
        let sel = self.model_id();
        let sel_image = self.is_image();
        let mut sorted: Vec<ApiModel> = self.models.clone();
        sorted.sort_by_key(|m| m.image);
        let mut hover_sub: Option<Sub> = None;
        let mut model_row_rect = Rect::NOTHING;
        let mut effort_row_rect = Rect::NOTHING;
        let eff_label = self.meta.effort.label();
        let cur_sub = self.model_sub;
        let resp = popup_area(ctx, Id::new("model_menu"), pos, pivot, 256.0, &p, 16.0, |ui| {
            let mut row = |ui: &mut Ui, label: &str, value: &str, sub: Sub, disabled: bool| -> Rect {
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), if disabled { Sense::hover() } else { Sense::click() });
                let open = cur_sub == Some(sub);
                if (resp.hovered() || open) && !disabled {
                    ui.painter().rect_filled(rect, cr(12.0), p.hover);
                }
                let op = if disabled { 0.4 } else { 1.0 };
                ui.painter().text(pos2(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, label, font(14.0), p.fg.gamma_multiply(op));
                paint_icon(ui, Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), Vec2::splat(14.0)), "chevron-right", p.muted.gamma_multiply(op));
                ui.painter().text(pos2(rect.right() - 30.0, rect.center().y), Align2::RIGHT_CENTER, value, font(13.0), p.muted.gamma_multiply(op));
                if resp.hovered() && !disabled {
                    hover_sub = Some(sub);
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                rect
            };
            model_row_rect = row(ui, "Model", &pretty_name(&sel), Sub::Model, false);
            ui.add_space(4.0);
            hline(ui, p.line);
            ui.add_space(4.0);
            effort_row_rect = row(ui, "Çaba", eff_label, Sub::Effort, sel_image);
        });
        // yan menü
        let mut fly_rect = None;
        let mut close = false;
        if let Some(sub) = self.model_sub {
            let anchor_y = if sub == Sub::Model { model_row_rect.bottom() } else { effort_row_rect.bottom() };
            let fpos = pos2(resp.rect.left() - 12.0, if up { anchor_y + 6.0 } else { anchor_y + 6.0 });
            let fr = popup_area(ctx, Id::new("model_fly"), fpos, Align2::RIGHT_BOTTOM, 224.0, &p, 16.0, |ui| match sub {
                Sub::Model => {
                    ScrollArea::vertical().max_height(ctx.screen_rect().height() * 0.6).show(ui, |ui| {
                        for m in &sorted {
                            let active = m.id == sel;
                            if menu_item(ui, &p, None, &pretty_name(&m.id), active, false, if active { Some("check") } else { None }).clicked() {
                                self.meta.model = m.id.clone();
                                close = true;
                            }
                        }
                    });
                }
                Sub::Effort => {
                    let mut e = self.meta.effort;
                    effort_dial(ui, &p, &mut e);
                    self.meta.effort = e;
                }
            });
            fly_rect = Some(fr.rect);
        }
        let ptr = ctx.input(|i| i.pointer.hover_pos());
        if let Some(s) = hover_sub {
            self.model_sub = Some(s);
        } else if let Some(pp) = ptr {
            let inside = resp.rect.expand(4.0).contains(pp) || fly_rect.map(|r| r.expand(14.0).contains(pp)).unwrap_or(false);
            if !inside {
                self.model_sub = None;
            }
        }
        let mut rects = vec![resp.rect, trig];
        if let Some(r) = fly_rect {
            rects.push(r);
        }
        if close || clicked_outside(ctx, &rects) || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.model_menu = false;
            self.model_sub = None;
            self.focus_input = true;
        }
    }
}

fn chip(ui: &mut Ui, p: &Pal, ic: &str, label: &str) -> Response {
    let tw = text_size(ui, label, font_m(13.0)).x;
    let w = 12.0 + 15.0 + 6.0 + tw + 6.0 + 13.0 + 10.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 36.0), Sense::click());
    let resp = hand(resp);
    ui.painter().rect_filled(rect, cr(18.0), if resp.hovered() { Pal::alpha(p.ink, 225) } else { p.ink });
    paint_icon(ui, Rect::from_center_size(pos2(rect.left() + 12.0 + 7.5, rect.center().y), Vec2::splat(15.0)), ic, p.ink_fg);
    ui.painter().text(pos2(rect.left() + 33.0, rect.center().y), Align2::LEFT_CENTER, label, font_m(13.0), p.ink_fg);
    paint_icon(ui, Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), Vec2::splat(13.0)), "x", Pal::alpha(p.ink_fg, 180));
    resp
}

/* ───────────── çaba kadranı ───────────── */

fn pt(c: Pos2, r: f32, deg: f32) -> Pos2 {
    let a = deg.to_radians();
    pos2(c.x + r * a.sin(), c.y - r * a.cos())
}

fn effort_dial(ui: &mut Ui, p: &Pal, effort: &mut Effort) {
    let levels = [(Effort::Low, -90.0f32), (Effort::Medium, 0.0), (Effort::High, 90.0)];
    let idx = levels.iter().position(|l| l.0 == *effort).unwrap_or(1);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 184.0), Sense::click_and_drag());
    let c = pos2(rect.center().x, rect.top() + 92.0);
    let id = resp.id;
    let mut drag: Option<f32> = ui.data(|d| d.get_temp(id));
    if resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let a = (pos.x - c.x).atan2(c.y - pos.y).to_degrees().clamp(-90.0, 90.0);
            drag = Some(a);
            let near = ((a + 90.0) / 90.0).round().clamp(0.0, 2.0) as usize;
            *effort = levels[near].0;
        }
    } else {
        drag = None;
    }
    ui.data_mut(|d| match drag {
        Some(v) => d.insert_temp(id, v),
        None => d.remove::<f32>(id),
    });
    if resp.hovered() {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.5 {
            let last: f64 = ui.data(|d| d.get_temp(id.with("w"))).unwrap_or(0.0);
            let now = ui.input(|i| i.time);
            if now - last > 0.14 {
                let n = (idx as i32 + if dy > 0.0 { 1 } else { -1 }).clamp(0, 2) as usize;
                *effort = levels[n].0;
                ui.data_mut(|d| d.insert_temp(id.with("w"), now));
            }
        }
    }
    let target = levels.iter().find(|l| l.0 == *effort).map(|l| l.1).unwrap_or(0.0);
    let rot = drag.unwrap_or_else(|| ui.ctx().animate_value_with_time(id.with("a"), target, 0.25));
    let near = ((rot + 90.0) / 90.0).round().clamp(0.0, 2.0) as usize;

    let painter = ui.painter();
    painter.circle_filled(c, 69.0, p.surface);
    painter.circle_stroke(c, 69.0, Stroke::new(1.0_f32, p.line));
    let top = c.y - 84.0 + 2.0;
    painter.add(Shape::convex_polygon(vec![pos2(c.x - 5.0, top), pos2(c.x + 5.0, top), pos2(c.x, top + 8.0)], p.fg, Stroke::NONE));
    painter.circle_filled(c + vec2(0.0, 6.0), 60.0, Color32::from_black_alpha(70));
    painter.circle_filled(c, 60.5, Color32::from_rgb(0x0b, 0x0b, 0x0d));
    for k in 0..72 {
        let a = k as f32 * 5.0 + rot;
        painter.line_segment([pt(c, 53.0, a), pt(c, 60.0, a)], Stroke::new(1.2_f32, Color32::from_rgb(0x44, 0x46, 0x4d)));
    }
    painter.circle_filled(c, 49.0, Color32::from_rgb(0x1d, 0x1e, 0x22));
    painter.circle_stroke(c, 49.0, Stroke::new(1.0_f32, Color32::from_white_alpha(34)));
    for (i, (_, a)) in levels.iter().enumerate() {
        let pos = pt(c, 36.0, -a + rot);
        let on = i == near;
        painter.circle_filled(pos, if on { 4.0 } else { 3.0 }, if on { Color32::WHITE } else { Color32::from_rgb(0x7d, 0x81, 0x8a) });
        if on {
            painter.circle_stroke(pos, 6.0, Stroke::new(1.0_f32, Color32::from_white_alpha(60)));
        }
    }
    painter.line_segment([pt(c, 50.0, 90.0 + rot), pt(c, 63.0, 90.0 + rot)], Stroke::new(13.0_f32, Color32::from_rgb(0x15, 0x16, 0x18)));
    painter.line_segment([pt(c, 51.0, 90.0 + rot), pt(c, 62.0, 90.0 + rot)], Stroke::new(1.0_f32, Color32::from_white_alpha(70)));
    // etiketler
    let y = rect.bottom() - 6.0;
    for (i, (e, _)) in levels.iter().enumerate() {
        let x = rect.center().x + (i as f32 - 1.0) * 68.0;
        painter.text(pos2(x, y), Align2::CENTER_CENTER, e.label(), if i == near { font_m(12.0) } else { font(12.0) }, if i == near { p.fg } else { p.muted });
    }
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(if resp.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab });
    }
}

/* ───────────── mesaj öğeleri ───────────── */

fn hover_state(ui: &Ui, ctx: &Context, id: &str) -> bool {
    let key = Id::new(("msg_rect", id));
    let prev: Option<Rect> = ctx.data(|d| d.get_temp(key));
    let _ = ui;
    prev.map(|r| ui.rect_contains_pointer(r)).unwrap_or(false)
}

fn track_rect(ctx: &Context, id: &str, r: Rect) {
    ctx.data_mut(|d| d.insert_temp(Id::new(("msg_rect", id)), r));
}

fn branch_nav(ui: &mut Ui, p: &Pal, b: &(String, usize, usize), acts: &mut Vec<MA>) {
    let (key, cur, total) = b;
    if icon_btn_sq(ui, p, "chevron-left", 28.0, 14.0, 14.0, false, false).on_hover_text("Önceki dal").clicked() && *cur > 0 {
        acts.push(MA::Branch(key.clone(), cur - 1));
    }
    ui.label(rt(format!("{}/{}", cur + 1, total), font(12.0), p.muted));
    if icon_btn_sq(ui, p, "chevron-right", 28.0, 14.0, 14.0, false, false).on_hover_text("Sonraki dal").clicked() && cur + 1 < *total {
        acts.push(MA::Branch(key.clone(), cur + 1));
    }
}

fn copy_btn(ui: &mut Ui, p: &Pal, m: &Message, copied: &Option<(String, f64)>, acts: &mut Vec<MA>) {
    let done = copied.as_ref().map(|c| c.0 == m.id).unwrap_or(false);
    if icon_btn(ui, p, if done { "check" } else { "copy" }, 32.0, 15.0, false, p.surface).on_hover_text(if done { "Kopyalandı" } else { "Kopyala" }).clicked() {
        acts.push(MA::Copy(m.id.clone(), m.content.clone()));
    }
}

#[allow(clippy::too_many_arguments)]
fn user_msg(ui: &mut Ui, ctx: &Context, p: &Pal, m: &Message, branch: Option<(String, usize, usize)>, edit: &mut Option<(String, String)>, copied: &Option<(String, f64)>, busy: bool, acts: &mut Vec<MA>) {
    let full_w = ui.available_width();
    let hovered = hover_state(ui, ctx, &m.id);
    let top = ui.cursor().top();
    ui.with_layout(Layout::top_down(Align::Max), |ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
        if !m.attachments.is_empty() {
            ui.allocate_ui_with_layout(vec2(full_w * 0.85, 0.0), Layout::right_to_left(Align::TOP).with_main_wrap(true), |ui| {
                for a in &m.attachments {
                    if let Some(d) = &a.data_url {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(112.0), Sense::hover());
                        let mut c = ui.new_child(UiBuilder::new().max_rect(r));
                        show_image(&mut c, d, &format!("att-{}", a.id), Vec2::splat(112.0), 16.0);
                        ui.painter().rect_stroke(r, cr(16.0), Stroke::new(1.0_f32, p.line), StrokeKind::Inside);
                    } else {
                        Frame::new().fill(p.surface).corner_radius(cr(16.0)).inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                icon(ui, "file-text", 16.0, p.fg);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    ui.label(rt(a.name.clone(), font_m(12.0), p.fg));
                                    ui.label(rt(format_size(a.size), font(11.0), p.muted));
                                });
                            });
                        });
                    }
                }
            });
        }
        let editing = edit.as_ref().map(|e| e.0 == m.id).unwrap_or(false);
        if editing {
            let (_, draft) = edit.as_mut().unwrap();
            let mut action = None;
            Frame::new().fill(p.surface).stroke(Stroke::new(1.0_f32, p.line)).corner_radius(cr(24.0)).inner_margin(Margin::same(12)).show(ui, |ui| {
                ui.set_width(full_w * 0.85 - 24.0);
                let r = ui.add(TextEdit::multiline(draft).frame(false).desired_rows(2).desired_width(f32::INFINITY).font(font(15.0)));
                r.request_focus();
                if r.has_focus() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) && !draft.trim().is_empty() {
                    action = Some(true);
                }
                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    action = Some(false);
                }
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if button(ui, "Kaydet ve gönder", None, font(14.0), BtnStyle::primary(p).round(), 16.0, 34.0, !draft.trim().is_empty()).clicked() {
                            action = Some(true);
                        }
                        if button(ui, "Vazgeç", None, font(14.0), BtnStyle::ghost(p).round(), 16.0, 34.0, true).clicked() {
                            action = Some(false);
                        }
                    });
                });
            });
            match action {
                Some(true) => acts.push(MA::Edit(m.id.clone(), draft.clone())),
                Some(false) => acts.push(MA::CancelEdit),
                None => {}
            }
        } else if !m.content.is_empty() {
            Frame::new().fill(p.surface).corner_radius(cr(24.0)).inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| {
                ui.set_max_width(full_w * 0.85 - 32.0);
                let mut job = text::LayoutJob::default();
                job.wrap.max_width = full_w * 0.85 - 32.0;
                job.append(&m.content, 0.0, text::TextFormat { font_id: font(15.0), color: p.fg, line_height: Some(24.0), ..Default::default() });
                ui.add(Label::new(job).wrap());
            });
        }
        if !editing {
            ui.allocate_ui_with_layout(vec2(full_w, 32.0), Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                if hovered || branch.is_some() {
                    if !busy && icon_btn(ui, p, "pencil", 32.0, 15.0, false, p.surface).on_hover_text("Düzenle").clicked() {
                        acts.push(MA::StartEdit(m.id.clone(), m.content.clone()));
                    }
                    copy_btn(ui, p, m, copied, acts);
                    if let Some(b) = &branch {
                        branch_nav(ui, p, b, acts);
                    }
                }
            });
        }
    });
    let bottom = ui.cursor().top();
    track_rect(ctx, &m.id, Rect::from_min_max(pos2(ui.max_rect().left(), top), pos2(ui.max_rect().right(), bottom)));
}

#[allow(clippy::too_many_arguments)]
fn assistant_msg(ui: &mut Ui, ctx: &Context, p: &Pal, st: &Settings, m: &Message, branch: Option<(String, usize, usize)>, copied: &Option<(String, f64)>, busy: bool, panel: &Option<(String, usize)>, is_last: bool, acts: &mut Vec<MA>) {
    let hovered = hover_state(ui, ctx, &m.id);
    let top = ui.cursor().top();
    let streaming = m.status == Status::Streaming;
    ui.spacing_mut().item_spacing = vec2(8.0, 0.0);

    // Düşünme süreci
    if let Some(r) = &m.reasoning {
        if !r.is_empty() || streaming {
            let thinking = streaming && m.content.is_empty();
            let id = Id::new(("reason_open", &m.id));
            let default_open = st.reasoning_open || thinking;
            let open: bool = ctx.data(|d| d.get_temp(id)).unwrap_or(default_open);
            let label = if thinking { "Düşünüyor…" } else { "Düşündü" };
            let tw = text_size(ui, label, font(14.0)).x;
            let (rect, resp) = ui.allocate_exact_size(vec2(tw + 24.0, 24.0), Sense::click());
            let col = if thinking {
                let t = (ctx.input(|i| i.time) * 3.0).sin() as f32 * 0.5 + 0.5;
                p.muted.lerp_to_gamma(p.fg, t)
            } else if resp.hovered() {
                p.fg
            } else {
                p.muted
            };
            ui.painter().text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, label, font(14.0), col);
            paint_icon(ui, Rect::from_center_size(pos2(rect.left() + tw + 12.0, rect.center().y), Vec2::splat(14.0)), if open { "chevron-down" } else { "chevron-right" }, col);
            if hand(resp).clicked() {
                ctx.data_mut(|d| d.insert_temp(id, !open));
            }
            if open && !r.is_empty() {
                ui.add_space(6.0);
                let start = ui.cursor().top();
                ui.horizontal_top(|ui| {
                    ui.add_space(18.0);
                    let mut job = text::LayoutJob::default();
                    job.wrap.max_width = ui.available_width();
                    job.append(r, 0.0, text::TextFormat { font_id: font(14.0), color: p.muted, line_height: Some(28.0), ..Default::default() });
                    ui.add(Label::new(job).wrap());
                });
                let end = ui.cursor().top();
                ui.painter().rect_filled(Rect::from_min_size(pos2(ui.min_rect().left(), start), vec2(2.0, end - start)), 0.0, p.line);
            }
            ui.add_space(12.0);
        }
    }
    if m.searching {
        ui.horizontal(|ui| {
            icon(ui, "globe", 14.0, p.muted);
            let t = (ctx.input(|i| i.time) * 3.0).sin() as f32 * 0.5 + 0.5;
            ui.label(rt("Web'de aranıyor…", font(14.0), p.muted.lerp_to_gamma(p.fg, t)));
        });
        ui.add_space(8.0);
        ctx.request_repaint();
    }
    if streaming && m.content.is_empty() && m.reasoning.is_none() && !m.searching {
        let (rect, _) = ui.allocate_exact_size(vec2(60.0, 32.0), Sense::hover());
        let t = ctx.input(|i| i.time) as f32;
        for k in 0..3 {
            let ph = (t * 5.2 - k as f32 * 0.9).sin().max(0.0);
            ui.painter().circle_filled(pos2(rect.left() + 3.0 + k as f32 * 12.0, rect.center().y - ph * 4.0), 3.0, Pal::alpha(p.muted, (90.0 + 165.0 * ph) as u8));
        }
        ctx.request_repaint();
    }
    if !m.content.is_empty() {
        let files = extract_code_blocks(&m.content);
        let active = panel.as_ref().filter(|(id, _)| id == &m.id).map(|(_, i)| *i);
        if let Some(i) = markdown::render_message(ui, p, &m.content, streaming, &files, active) {
            acts.push(MA::Open(m.id.clone(), i));
        }
    }
    if let Some(img) = &m.image {
        ui.add_space(12.0);
        let w = ui.available_width().min(420.0);
        let (rect, _) = ui.allocate_exact_size(vec2(w, w), Sense::hover());
        let mut c = ui.new_child(UiBuilder::new().max_rect(rect));
        show_image(&mut c, img, &format!("gen-{}", m.id), Vec2::splat(w), 24.0);
        ui.painter().rect_stroke(rect, cr(24.0), Stroke::new(1.0_f32, p.line), StrokeKind::Inside);
    }
    if !m.sources.is_empty() {
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            icon(ui, "globe", 12.0, p.muted);
            ui.label(rt("Kaynaklar", font_m(12.0), p.muted));
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            for (i, s) in m.sources.iter().enumerate() {
                let t = crate::view_sidebar::ellipsize(ui, &s.title, font(13.0), 200.0);
                let label = format!("{}  {}", i + 1, t);
                let w = text_size(ui, &label, font(13.0)).x + 28.0;
                let (rect, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
                let resp = hand(resp);
                if resp.hovered() {
                    ui.painter().rect_filled(rect, cr(15.0), p.surface);
                }
                ui.painter().rect_stroke(rect, cr(15.0), Stroke::new(1.0_f32, p.line), StrokeKind::Inside);
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, font(13.0), p.fg);
                if resp.on_hover_text(&s.snippet).clicked() {
                    acts.push(MA::Url(s.url.clone()));
                }
            }
        });
    }
    if m.status == Status::Error {
        let code = m.error.clone().unwrap_or_default();
        let (t, d, retry) = error_info(&code);
        ui.add_space(8.0);
        Frame::new().stroke(Stroke::new(1.0_f32, Pal::alpha(p.red, 90))).fill(Pal::alpha(p.red, 14)).corner_radius(cr(16.0)).inner_margin(Margin::symmetric(16, 12)).show(ui, |ui| {
            ui.horizontal(|ui| {
                icon(ui, "circle-alert", 16.0, p.red);
                ui.label(rt(t, font_m(14.0), p.red));
            });
            ui.add_space(4.0);
            ui.add(Label::new(rt(d, font(13.0), p.muted)).wrap());
            if retry {
                ui.add_space(8.0);
                if button(ui, "Tekrar dene", Some("refresh-cw"), font_m(13.0), BtnStyle::outline(p).round(), 14.0, 32.0, !busy).clicked() {
                    acts.push(MA::Retry(m.id.clone()));
                }
            }
        });
    }
    if m.status == Status::Stopped && m.content.is_empty() {
        ui.label(rt("Yanıt durduruldu.", font(13.0), p.muted));
    }
    if !streaming && m.status != Status::Error {
        ui.add_space(8.0);
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 32.0), Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if hovered || branch.is_some() || is_last {
                if let Some(b) = &branch {
                    branch_nav(ui, p, b, acts);
                }
                if !m.content.is_empty() {
                    copy_btn(ui, p, m, copied, acts);
                }
                if !busy && icon_btn(ui, p, "refresh-cw", 32.0, 15.0, false, p.surface).on_hover_text("Yeniden üret").clicked() {
                    acts.push(MA::Regen(m.id.clone()));
                }
            }
        });
    }
    let bottom = ui.cursor().top();
    track_rect(ctx, &m.id, Rect::from_min_max(pos2(ui.max_rect().left(), top), pos2(ui.max_rect().right(), bottom)));
}
