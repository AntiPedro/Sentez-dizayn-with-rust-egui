//! Yazma alanı (composer), artı menüsü, model seçici ve çaba kadranı.
use super::*;

impl App {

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
                            show_image(&mut c, d, Vec2::splat(36.0), 12.0, 128);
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
