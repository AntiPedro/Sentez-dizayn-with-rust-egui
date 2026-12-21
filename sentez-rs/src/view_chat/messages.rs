//! Mesaj listesi: kullanıcı/asistan baloncukları, dallar, kopyala/düzenle eylemleri.
use super::*;
use crate::markdown;

/// Görünür alanın bu kadar piksel dışındaki mesajlar çizilmez.
const CULL_MARGIN: f32 = 500.0;

/// Mesajın yüksekliğini etkileyen her şeyin özeti. Değişirse ölçüm geçersiz olur ve mesaj yeniden çizilir.
fn layout_key(ctx: &Context, width: f32, m: &Message, is_last: bool, has_branch: bool, editing: bool, reasoning_open: bool) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (width.round() as i32).hash(&mut h);
    m.content.len().hash(&mut h);
    m.reasoning.as_ref().map(|r| r.len()).hash(&mut h);
    (m.status as u8).hash(&mut h);
    m.searching.hash(&mut h);
    m.error.hash(&mut h);
    m.image.is_some().hash(&mut h);
    m.attachments.len().hash(&mut h);
    m.sources.len().hash(&mut h);
    (is_last, has_branch, editing, reasoning_open).hash(&mut h);
    ctx.data(|d| d.get_temp::<bool>(Id::new(("reason_open", &m.id)))).hash(&mut h);
    h.finish()
}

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

impl App {
    /* ───────────── mesajlar ───────────── */

    pub(super) fn draw_messages(&mut self, ui: &mut Ui, ctx: &Context) {
        let p = self.pal;
        let now = ctx.input(|i| i.time);
        if self.copied.as_ref().map(|c| c.1 < now).unwrap_or(false) {
            self.copied = None;
        }
        let jump = std::mem::take(&mut self.jump_bottom);
        let mut acts: Vec<MA> = vec![];
        let show_jump;
        let scroll_rect;
        let scroll_y;
        let content_h;
        {
            let App { convs, active, edit, copied, panel, settings, streams, md, heights, heights_conv, culled, .. } = self;
            *culled = 0;
            let Some(conv) = active.as_ref().and_then(|id| convs.iter().find(|c| &c.id == id)) else { return };
            if heights_conv.as_deref() != Some(conv.id.as_str()) {
                heights.clear();
                *heights_conv = Some(conv.id.clone());
            }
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
                    // Satır aralığı sabit olsun: atlanan mesajlarla çizilenlerin yüksekliği birebir aynı kalır.
                    ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                    let width = ui.available_width();
                    let clip = ui.clip_rect();
                    let total = conv.messages.len();
                    for (i, m) in conv.messages.iter().enumerate() {
                        let key = if i == 0 { "root".to_string() } else { conv.messages[i - 1].id.clone() };
                        let branch = conv.forks.get(&key).filter(|f| f.variants.len() > 1).map(|f| (key.clone(), f.current, f.variants.len()));
                        let is_last = i + 1 == total;
                        let editing = edit.as_ref().map(|e| e.0 == m.id).unwrap_or(false);
                        let lk = layout_key(ctx, width, m, is_last, branch.is_some(), editing, settings.reasoning_open);
                        let top = ui.cursor().top();

                        // Ekran dışındaki, daha önce ölçülmüş mesajı çizmeden aynı yüksekliği ayır.
                        if !is_last && m.status != Status::Streaming && !m.searching {
                            if let Some((k, h)) = heights.get(&m.id) {
                                if *k == lk && top.abs() < 1.0e7 && (top + *h < clip.top() - CULL_MARGIN || top > clip.bottom() + CULL_MARGIN) {
                                    ui.allocate_space(vec2(width, *h));
                                    *culled += 1;
                                    continue;
                                }
                            }
                        }

                        if m.role == Role::User {
                            user_msg(ui, ctx, &p, m, branch, edit, copied, busy, &mut acts);
                        } else {
                            assistant_msg(ui, ctx, &p, settings, md, m, branch, copied, busy, &panel_active, is_last, &mut acts);
                        }
                        ui.add_space(32.0);
                        // Kaydırma konumu geçici olarak uç değerdeyken (ilk kare, "en alta atla") ölçüm güvenilmez
                        let h = ui.cursor().top() - top;
                        if top.abs() < 1.0e7 && h.is_finite() && h >= 0.0 {
                            heights.insert(m.id.clone(), (lk, h));
                        }
                    }
                    ui.add_space(24.0);
                });
            });
            let max = (out.content_size.y - out.inner_rect.height()).max(0.0);
            scroll_y = out.state.offset.y;
            content_h = out.content_size.y;
            show_jump = max - scroll_y > 80.0;
        }
        // Kaydırma bittikten sonra son bir kare daha çiz: fare üstü düğmeleri bir önceki kareye göre konumlanır
        self.content_h = content_h;
        if (scroll_y - self.last_scroll_y).abs() > 0.5 {
            self.last_scroll_y = scroll_y;
            ctx.request_repaint();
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
                        show_image(&mut c, d, Vec2::splat(112.0), 16.0, 256);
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
fn assistant_msg(ui: &mut Ui, ctx: &Context, p: &Pal, st: &Settings, md: &mut markdown::MdCache, m: &Message, branch: Option<(String, usize, usize)>, copied: &Option<(String, f64)>, busy: bool, panel: &Option<(String, usize)>, is_last: bool, acts: &mut Vec<MA>) {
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
        let parsed = md.get(&m.id, &m.content, streaming);
        let active = panel.as_ref().filter(|(id, _)| id == &m.id).map(|(_, i)| *i);
        if let Some(i) = markdown::render_message(ui, p, &parsed, streaming, active) {
            acts.push(MA::Open(m.id.clone(), i));
        }
    }
    if let Some(img) = &m.image {
        ui.add_space(12.0);
        let w = ui.available_width().min(420.0);
        let (rect, _) = ui.allocate_exact_size(vec2(w, w), Sense::hover());
        let mut c = ui.new_child(UiBuilder::new().max_rect(rect));
        show_image(&mut c, img, Vec2::splat(w), 24.0, 900);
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
