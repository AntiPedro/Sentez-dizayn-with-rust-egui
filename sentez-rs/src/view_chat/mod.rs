//! Ana alan: üst çubuk, karşılama ekranı. Mesaj listesi `messages`, yazma alanı ve seçiciler `composer` modülünde.
use crate::api::error_info;
use crate::app::*;
use crate::codeblocks::extract_code_blocks;
use crate::model::*;
use crate::models::{pretty_name, ApiModel};
use crate::theme::*;
use crate::ui::*;
use base64::Engine;
use egui::*;

mod composer;
mod messages;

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

thread_local! {
    /// Bu oturumda gösterilen blob görsellerinin adresleri; sohbet değişince egui önbelleğinden atılır.
    static SHOWN: std::cell::RefCell<std::collections::HashSet<String>> = std::cell::RefCell::new(Default::default());
}

/// Gösterilen görsellerin RAM'deki (ham bayt + çözülmüş doku) kopyalarını bırakır.
pub fn forget_shown_images(ctx: &Context) {
    SHOWN.with(|s| {
        for u in s.borrow_mut().drain() {
            ctx.forget_image(&u);
        }
    });
}

/// Eski biçim (data URL) için geriye dönük uyumluluk.
fn legacy_uri(src: &str) -> Option<(String, Option<Vec<u8>>)> {
    if let Some(rest) = src.strip_prefix("data:") {
        let (meta, b64) = rest.split_once(',')?;
        let ext = if meta.contains("svg") { "svg" } else { "img" };
        let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim()).ok()?;
        return Some((format!("bytes://legacy-{:x}.{ext}", src.len() ^ bytes.len()), Some(bytes)));
    }
    Some((src.to_string(), None))
}

/// Görseli gösterir. `blob:` görseller diskten, `max_px` ile küçültülmüş hâliyle yüklenir ve
/// baytlar yalnızca bir kez egui'ye verilir (eskiden her karede base64 çözülüp kopyalanıyordu).
pub(super) fn show_image(ui: &mut Ui, src: &str, size: Vec2, radius: f32, max_px: u32) {
    let ctx = ui.ctx().clone();
    if let Some(name) = blob_name(src) {
        let ext = if name.ends_with(".svg") { "svg" } else { "img" };
        let uri = format!("bytes://b-{name}-{max_px}.{ext}");
        if ctx.try_load_bytes(&uri).is_err() {
            match blob_display(src, max_px) {
                Some(b) => ctx.include_bytes(uri.clone(), b),
                None => return,
            }
        }
        SHOWN.with(|s| {
            let mut s = s.borrow_mut();
            if !s.contains(&uri) {
                s.insert(uri.clone());
            }
        });
        ui.add(Image::from_uri(uri).fit_to_exact_size(size).corner_radius(cr(radius)));
    } else if let Some((uri, bytes)) = legacy_uri(src) {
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

}
