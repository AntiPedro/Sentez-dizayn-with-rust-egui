//! Kenar çubuğu: yeni sohbet, arama, sabitlenenler, klasörler, tarihe göre gruplar, kullanım ve ayarlar.
use crate::app::*;
use crate::model::*;
use crate::theme::*;
use crate::ui::*;
use egui::*;

enum Act {
    New,
    NewIn(String),
    Search,
    Select(String),
    Pin(String),
    Delete(String),
    Rename(String, String),
    Move(String, Option<String>),
    CreateFolder(String, Option<String>),
    RenameFolder(String, String),
    DeleteFolder(String),
    Usage,
    Settings,
    Close,
}

#[derive(Clone)]
struct Row {
    id: String,
    title: String,
    pinned: bool,
    folder: Option<String>,
    updated: i64,
}

impl App {
    pub fn draw_sidebar(&mut self, ctx: &Context) {
        let p = self.pal;
        let t = ctx.animate_bool_with_time_and_easing(Id::new("sb_anim"), self.meta.sidebar_open, 0.28, emath::easing::cubic_out);
        if t <= 0.001 {
            return;
        }
        let mut acts: Vec<Act> = vec![];
        SidePanel::left("sidebar")
            .exact_width(272.0 * t)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(p.side))
            .show(ctx, |ui| {
                let full = Rect::from_min_size(ui.max_rect().min, vec2(272.0, ui.max_rect().height()));
                let mut inner = ui.new_child(UiBuilder::new().max_rect(full).layout(Layout::top_down(Align::Min)));
                inner.set_clip_rect(ui.clip_rect());
                self.sidebar_contents(&mut inner, &mut acts);
            });
        self.conv_menu_popup(ctx, &mut acts);
        self.apply_sidebar_acts(ctx, acts);
    }

    fn sidebar_contents(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        let p = self.pal;
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        // Üst: ad + kapat
        ui.allocate_ui_with_layout(vec2(272.0, 56.0), Layout::left_to_right(Align::Center), |ui| {
            ui.add_space(16.0);
            ui.label(rt("Sentez", font_sb(16.0), p.fg));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(8.0);
                if icon_btn_sq(ui, &p, "panel-left", 36.0, 18.0, 12.0, false, false).on_hover_text("Kenar çubuğunu kapat").clicked() {
                    acts.push(Act::Close);
                }
            });
        });
        // Gezinme
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.set_width(256.0);
                let (r, resp) = ui.allocate_exact_size(vec2(256.0, 36.0), Sense::click());
                let resp = hand(resp);
                if resp.hovered() {
                    ui.painter().rect_filled(r, cr(8.0), p.hover);
                }
                let c = pos2(r.left() + 8.0 + 12.0, r.center().y);
                ui.painter().circle_filled(c, 12.0, p.ink);
                paint_icon(ui, Rect::from_center_size(c, Vec2::splat(15.0)), "plus", p.ink_fg);
                ui.painter().text(pos2(r.left() + 8.0 + 24.0 + 10.0, r.center().y), Align2::LEFT_CENTER, "Yeni sohbet", font(14.0), p.fg);
                if resp.clicked() {
                    acts.push(Act::New);
                }
                ui.add_space(1.0);
                let (r, resp) = ui.allocate_exact_size(vec2(256.0, 36.0), Sense::click());
                let resp = hand(resp);
                if resp.hovered() {
                    ui.painter().rect_filled(r, cr(8.0), p.hover);
                }
                paint_icon(ui, Rect::from_center_size(pos2(r.left() + 20.0, r.center().y), Vec2::splat(16.0)), "search", p.fg);
                ui.painter().text(pos2(r.left() + 42.0, r.center().y), Align2::LEFT_CENTER, "Ara", font(14.0), p.fg);
                if resp.hovered() {
                    ui.painter().text(pos2(r.right() - 8.0, r.center().y), Align2::RIGHT_CENTER, "Ctrl K", font(12.0), p.muted);
                }
                if resp.clicked() {
                    acts.push(Act::Search);
                }
            });
        });
        ui.add_space(20.0);

        // Liste
        let rows: Vec<Row> = {
            let mut v: Vec<Row> = self
                .convs
                .iter()
                .map(|c| Row { id: c.id.clone(), title: c.title.clone(), pinned: c.pinned, folder: c.folder_id.clone(), updated: c.updated_at })
                .collect();
            v.sort_by(|a, b| b.updated.cmp(&a.updated));
            v
        };
        let folders = self.meta.folders.clone();
        let folder_ids: std::collections::HashSet<String> = folders.iter().map(|f| f.id.clone()).collect();
        let bottom_h = 96.0;
        let h = (ui.available_height() - bottom_h).max(60.0);
        ScrollArea::vertical().id_salt("sb_scroll").max_height(h).auto_shrink([false, false]).show(ui, |ui| {
            ui.set_width(272.0);
            Frame::new().inner_margin(Margin::symmetric(8, 0)).show(ui, |ui| {
                ui.set_width(256.0);
                ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                let pinned: Vec<&Row> = rows.iter().filter(|r| r.pinned).collect();
                if !pinned.is_empty() {
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);
                        icon(ui, "pin", 11.0, p.muted);
                        ui.label(rt("Sabitlenenler", font(12.0), p.muted));
                    });
                    ui.add_space(6.0);
                    for r in &pinned {
                        self.conv_row(ui, r, acts, 0.0);
                    }
                    ui.add_space(16.0);
                }
                // Klasörler
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.label(rt("Klasörler", font(12.0), p.muted));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_btn_sq(ui, &p, "folder-plus", 24.0, 13.0, 6.0, false, false).on_hover_text("Yeni klasör").clicked() {
                            self.creating_folder = Some(None);
                            self.folder_name.clear();
                        }
                    });
                });
                ui.add_space(4.0);
                if let Some(move_id) = self.creating_folder.clone() {
                    let mut done = None;
                    let r = ui.add(TextEdit::singleline(&mut self.folder_name).hint_text("Klasör adı").desired_width(256.0).margin(Margin::symmetric(10, 6)).font(font(14.0)));
                    r.request_focus();
                    if ui.input(|i| i.key_pressed(Key::Enter)) {
                        done = Some(true);
                    } else if ui.input(|i| i.key_pressed(Key::Escape)) {
                        done = Some(false);
                    }
                    if let Some(ok) = done {
                        if ok {
                            acts.push(Act::CreateFolder(self.folder_name.clone(), move_id));
                        }
                        self.creating_folder = None;
                    }
                }
                if folders.is_empty() && self.creating_folder.is_none() {
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);
                        ui.label(rt("Sohbetlerini düzenlemek için klasör oluştur.", font(12.0), Pal::alpha(p.muted, 210)));
                    });
                }
                for f in &folders {
                    let items: Vec<&Row> = rows.iter().filter(|r| !r.pinned && r.folder.as_deref() == Some(f.id.as_str())).collect();
                    let open = !self.meta.collapsed.get(&f.id).copied().unwrap_or(false);
                    if let Some((rid, name)) = self.renaming_folder.clone() {
                        if rid == f.id {
                            let mut name = name;
                            let r = ui.add(TextEdit::singleline(&mut name).desired_width(256.0).margin(Margin::symmetric(10, 6)).font(font(14.0)));
                            r.request_focus();
                            if ui.input(|i| i.key_pressed(Key::Enter)) {
                                acts.push(Act::RenameFolder(rid.clone(), name.clone()));
                                self.renaming_folder = None;
                            } else if ui.input(|i| i.key_pressed(Key::Escape)) {
                                self.renaming_folder = None;
                            } else {
                                self.renaming_folder = Some((rid, name));
                            }
                            continue;
                        }
                    }
                    let (rect, resp) = ui.allocate_exact_size(vec2(256.0, 32.0), Sense::click());
                    let hov = resp.hovered() || ui.rect_contains_pointer(rect);
                    if hov || self.pending_folder.as_deref() == Some(f.id.as_str()) {
                        ui.painter().rect_filled(rect, cr(8.0), p.hover);
                    }
                    paint_icon(ui, Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), Vec2::splat(13.0)), if open { "chevron-down" } else { "chevron-right" }, p.muted);
                    paint_icon(ui, Rect::from_center_size(pos2(rect.left() + 36.0, rect.center().y), Vec2::splat(14.0)), "folder", p.muted);
                    let name_w = if hov { 100.0 } else { 170.0 };
                    let name = ellipsize(ui, &f.name, font(14.0), name_w);
                    ui.painter().text(pos2(rect.left() + 50.0, rect.center().y), Align2::LEFT_CENTER, name, font(14.0), p.fg);
                    let mut handled = false;
                    if self.confirm_folder.as_deref() == Some(f.id.as_str()) {
                        let ok = Rect::from_center_size(pos2(rect.right() - 38.0, rect.center().y), Vec2::splat(28.0));
                        let no = Rect::from_center_size(pos2(rect.right() - 10.0, rect.center().y), Vec2::splat(28.0));
                        ui.painter().text(pos2(ok.left() - 4.0, rect.center().y), Align2::RIGHT_CENTER, "Sil?", font(12.0), p.muted);
                        ui.painter().circle_filled(ok.center(), 14.0, p.ink);
                        paint_icon(ui, Rect::from_center_size(ok.center(), Vec2::splat(13.0)), "check", p.ink_fg);
                        paint_icon(ui, Rect::from_center_size(no.center(), Vec2::splat(13.0)), "x", p.fg);
                        if hand(ui.interact(ok, ui.id().with(("fok", &f.id)), Sense::click())).clicked() {
                            acts.push(Act::DeleteFolder(f.id.clone()));
                            self.confirm_folder = None;
                        }
                        if hand(ui.interact(no, ui.id().with(("fno", &f.id)), Sense::click())).clicked() {
                            self.confirm_folder = None;
                        }
                        handled = true;
                    } else if hov {
                        let btns = [("plus", 0usize), ("pencil", 1), ("trash-2", 2)];
                        for (i, (n, k)) in btns.iter().enumerate() {
                            let c = pos2(rect.right() - 16.0 - (2 - i) as f32 * 28.0, rect.center().y);
                            let br = Rect::from_center_size(c, Vec2::splat(28.0));
                            let r = hand(ui.interact(br, ui.id().with(("fb", &f.id, k)), Sense::click()));
                            if r.hovered() {
                                ui.painter().circle_filled(br.center(), 14.0, p.bg);
                            }
                            paint_icon(ui, Rect::from_center_size(br.center(), Vec2::splat(if *k == 0 { 13.0 } else { 12.0 })), n, p.muted);
                            if r.clicked() {
                                handled = true;
                                match k {
                                    0 => {
                                        acts.push(Act::NewIn(f.id.clone()));
                                        self.meta.collapsed.insert(f.id.clone(), false);
                                    }
                                    1 => self.renaming_folder = Some((f.id.clone(), f.name.clone())),
                                    _ => self.confirm_folder = Some(f.id.clone()),
                                }
                            }
                        }
                    } else {
                        ui.painter().text(pos2(rect.right() - 8.0, rect.center().y), Align2::RIGHT_CENTER, if items.is_empty() { String::new() } else { items.len().to_string() }, font(11.0), p.muted);
                    }
                    if resp.clicked() && !handled {
                        self.meta.collapsed.insert(f.id.clone(), open);
                    }
                    hand(resp);
                    if open && !items.is_empty() {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                            ui.add_space(12.0);
                            let (lr, _) = ui.allocate_exact_size(vec2(1.0, 0.0), Sense::hover());
                            let _ = lr;
                            ui.add_space(6.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                                let top = ui.cursor().top();
                                for r in &items {
                                    self.conv_row(ui, r, acts, 18.0);
                                }
                                let bottom = ui.cursor().top();
                                ui.painter().line_segment([pos2(ui.min_rect().left() - 6.0, top), pos2(ui.min_rect().left() - 6.0, bottom)], Stroke::new(1.0_f32, p.line));
                            });
                        });
                    }
                    ui.add_space(2.0);
                }
                ui.add_space(16.0);

                // Tarihe göre gruplar
                let loose: Vec<&Row> = rows.iter().filter(|r| !r.pinned && (r.folder.is_none() || !folder_ids.contains(r.folder.as_ref().unwrap()))).collect();
                let any_in_folder = rows.iter().any(|r| r.folder.as_ref().map(|f| folder_ids.contains(f)).unwrap_or(false));
                if loose.is_empty() && pinned.is_empty() && !any_in_folder {
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);
                        ui.label(rt("Henüz sohbet yok.\nİlk mesajını yazarak başla.", font(12.0), p.muted));
                    });
                } else {
                    let mut last = "";
                    for r in loose {
                        let g = group_label(r.updated);
                        if g != last {
                            if !last.is_empty() {
                                ui.add_space(16.0);
                            }
                            ui.horizontal(|ui| {
                                ui.add_space(8.0);
                                ui.label(rt(g, font(12.0), p.muted));
                            });
                            ui.add_space(6.0);
                            last = g;
                        }
                        self.conv_row(ui, r, acts, 0.0);
                    }
                }
            });
        });

        // Alt: kullanım + ayarlar
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                let usage = self.meta.usage.get(&day_key()).cloned().unwrap_or_default();
                let tokens = usage.tokens_in + usage.tokens_out;
                let ttxt = if tokens >= 1000 { format!("{:.1}k", tokens as f32 / 1000.0) } else { tokens.to_string() };
                let (r, resp) = ui.allocate_exact_size(vec2(256.0, 32.0), Sense::click());
                let resp = hand(resp);
                if resp.hovered() {
                    ui.painter().rect_filled(r, cr(8.0), p.hover);
                }
                paint_icon(ui, Rect::from_center_size(pos2(r.left() + 20.0, r.center().y), Vec2::splat(14.0)), "chart-no-axes-column", p.muted);
                ui.painter().text(pos2(r.left() + 42.0, r.center().y), Align2::LEFT_CENTER, format!("Bugün: {} yanıt · ~{} token", usage.msgs, ttxt), font(12.0), if resp.hovered() { p.fg } else { p.muted });
                if resp.clicked() {
                    acts.push(Act::Usage);
                }
                let (r, resp) = ui.allocate_exact_size(vec2(256.0, 48.0), Sense::click());
                let resp = hand(resp);
                if resp.hovered() {
                    ui.painter().rect_filled(r, cr(8.0), p.hover);
                }
                let name = self.settings.user_name.trim().to_string();
                let c = pos2(r.left() + 8.0 + 16.0, r.center().y);
                ui.painter().circle_filled(c, 16.0, p.hover);
                if let Some(ch) = name.chars().next() {
                    ui.painter().text(c, Align2::CENTER_CENTER, ch.to_uppercase().to_string(), font(14.0), p.fg);
                } else {
                    paint_icon(ui, Rect::from_center_size(c, Vec2::splat(16.0)), "settings", p.fg);
                }
                ui.painter().text(pos2(r.left() + 8.0 + 32.0 + 10.0, r.center().y), Align2::LEFT_CENTER, if name.is_empty() { "Ayarlar" } else { &name }, font(14.0), p.fg);
                if !name.is_empty() {
                    paint_icon(ui, Rect::from_center_size(pos2(r.right() - 16.0, r.center().y), Vec2::splat(16.0)), "settings", p.muted);
                }
                if resp.clicked() {
                    acts.push(Act::Settings);
                }
            });
        });
    }

    fn conv_row(&mut self, ui: &mut Ui, r: &Row, acts: &mut Vec<Act>, indent: f32) {
        let p = self.pal;
        let w = 256.0 - indent;
        if let Some((rid, title)) = self.renaming.clone() {
            if rid == r.id {
                let mut title = title;
                let resp = ui.add(TextEdit::singleline(&mut title).desired_width(w).margin(Margin::symmetric(10, 6)).font(font(14.0)));
                resp.request_focus();
                if ui.input(|i| i.key_pressed(Key::Enter)) {
                    acts.push(Act::Rename(rid, title));
                    self.renaming = None;
                } else if ui.input(|i| i.key_pressed(Key::Escape)) {
                    self.renaming = None;
                } else {
                    self.renaming = Some((rid, title));
                }
                return;
            }
        }
        let (rect, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
        let active = self.active.as_deref() == Some(r.id.as_str());
        let menu_open = self.conv_menu.as_ref().map(|m| m.0 == r.id).unwrap_or(false);
        let hov = ui.rect_contains_pointer(rect);
        if active || menu_open || hov {
            ui.painter().rect_filled(rect, cr(8.0), p.hover);
        }
        let mut x = rect.left() + 8.0;
        if r.pinned {
            paint_icon(ui, Rect::from_center_size(pos2(x + 5.5, rect.center().y), Vec2::splat(11.0)), "pin", p.muted);
            x += 17.0;
        }
        let tw = if hov || active || menu_open { w - (x - rect.left()) - 34.0 } else { w - (x - rect.left()) - 8.0 };
        let title = ellipsize(ui, &r.title, font(14.0), tw);
        ui.painter().text(pos2(x, rect.center().y), Align2::LEFT_CENTER, title, font(14.0), p.fg);

        let mut handled = false;
        if self.confirm_del.as_deref() == Some(r.id.as_str()) {
            ui.painter().rect_filled(rect, cr(8.0), p.hover);
            ui.painter().rect_filled(Rect::from_min_max(pos2(rect.right() - 84.0, rect.top() + 1.0), rect.right_bottom() - vec2(1.0, 1.0)), cr(8.0), p.hover);
            let ok = Rect::from_center_size(pos2(rect.right() - 38.0, rect.center().y), Vec2::splat(28.0));
            let no = Rect::from_center_size(pos2(rect.right() - 10.0, rect.center().y), Vec2::splat(28.0));
            ui.painter().text(pos2(ok.left() - 4.0, rect.center().y), Align2::RIGHT_CENTER, "Sil?", font(12.0), p.muted);
            ui.painter().circle_filled(ok.center(), 14.0, p.ink);
            paint_icon(ui, Rect::from_center_size(ok.center(), Vec2::splat(13.0)), "check", p.ink_fg);
            paint_icon(ui, Rect::from_center_size(no.center(), Vec2::splat(13.0)), "x", p.fg);
            if hand(ui.interact(ok, ui.id().with(("dok", &r.id)), Sense::click())).clicked() {
                acts.push(Act::Delete(r.id.clone()));
                self.confirm_del = None;
            }
            if hand(ui.interact(no, ui.id().with(("dno", &r.id)), Sense::click())).clicked() {
                self.confirm_del = None;
            }
            handled = true;
        } else if hov || active || menu_open {
            let br = Rect::from_center_size(pos2(rect.right() - 18.0, rect.center().y), Vec2::splat(28.0));
            let r2 = hand(ui.interact(br, ui.id().with(("more", &r.id)), Sense::click()));
            if r2.hovered() || menu_open {
                ui.painter().circle_filled(br.center(), 14.0, p.bg);
            }
            paint_icon(ui, Rect::from_center_size(br.center(), Vec2::splat(15.0)), "ellipsis", if r2.hovered() { p.fg } else { p.muted });
            if r2.clicked() {
                self.conv_menu = if menu_open { None } else { Some((r.id.clone(), br)) };
                handled = true;
            }
        }
        if hand(resp).clicked() && !handled {
            acts.push(Act::Select(r.id.clone()));
        }
    }

    fn conv_menu_popup(&mut self, ctx: &Context, acts: &mut Vec<Act>) {
        let Some((cid, anchor)) = self.conv_menu.clone() else { return };
        let Some(conv) = self.conv(&cid).cloned() else {
            self.conv_menu = None;
            return;
        };
        let p = self.pal;
        let folders = self.meta.folders.clone();
        let mut close = false;
        let resp = popup_area(ctx, Id::new("conv_menu"), pos2(anchor.right(), anchor.bottom() + 4.0), Align2::RIGHT_TOP, 224.0, &p, 16.0, |ui| {
            if menu_item(ui, &p, Some(if conv.pinned { "pin-off" } else { "pin" }), if conv.pinned { "Sabitlemeyi kaldır" } else { "Sabitle" }, false, false, None).clicked() {
                acts.push(Act::Pin(cid.clone()));
                close = true;
            }
            if menu_item(ui, &p, Some("pencil"), "Yeniden adlandır", false, false, None).clicked() {
                self.renaming = Some((cid.clone(), conv.title.clone()));
                close = true;
            }
            ui.add_space(4.0);
            hline(ui, p.line);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.label(rt("KLASÖR", font(11.0), p.muted));
            });
            for f in &folders {
                let cur = conv.folder_id.as_deref() == Some(f.id.as_str());
                if menu_item(ui, &p, Some("folder"), &f.name, false, false, if cur { Some("check") } else { None }).clicked() {
                    acts.push(Act::Move(cid.clone(), Some(f.id.clone())));
                    close = true;
                }
            }
            if menu_item(ui, &p, Some("folder-plus"), "Yeni klasör…", false, false, None).clicked() {
                self.creating_folder = Some(Some(cid.clone()));
                self.folder_name.clear();
                close = true;
            }
            if conv.folder_id.is_some() && menu_item(ui, &p, Some("folder-minus"), "Klasörden çıkar", false, false, None).clicked() {
                acts.push(Act::Move(cid.clone(), None));
                close = true;
            }
            ui.add_space(4.0);
            hline(ui, p.line);
            ui.add_space(4.0);
            if menu_item(ui, &p, Some("trash-2"), "Sil", false, true, None).clicked() {
                self.confirm_del = Some(cid.clone());
                close = true;
            }
        });
        if close || clicked_outside(ctx, &[resp.rect, anchor]) || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.conv_menu = None;
        }
    }

    fn apply_sidebar_acts(&mut self, ctx: &Context, acts: Vec<Act>) {
        for a in acts {
            match a {
                Act::New => self.new_chat(None),
                Act::NewIn(f) => self.new_chat(Some(f)),
                Act::Search => {
                    self.search_open = true;
                    self.search_q.clear();
                    self.search_cursor = 0;
                    self.search_filter = "all".into();
                }
                Act::Select(id) => self.select(&id),
                Act::Pin(id) => self.toggle_pin(&id),
                Act::Delete(id) => self.delete_conv(&id),
                Act::Rename(id, t) => self.rename_conv(&id, &t),
                Act::Move(id, f) => self.move_to_folder(&id, f),
                Act::CreateFolder(name, mv) => {
                    if let Some(fid) = self.add_folder(&name) {
                        if let Some(id) = mv {
                            self.move_to_folder(&id, Some(fid));
                        }
                    }
                }
                Act::RenameFolder(id, n) => {
                    if !n.trim().is_empty() {
                        if let Some(f) = self.meta.folders.iter_mut().find(|f| f.id == id) {
                            f.name = n.trim().chars().take(40).collect();
                        }
                    }
                }
                Act::DeleteFolder(id) => self.delete_folder(&id),
                Act::Usage => {
                    self.settings_open = true;
                    self.settings_tab = SettingsTab::Usage;
                }
                Act::Settings => {
                    self.settings_open = true;
                    self.settings_tab = SettingsTab::General;
                }
                Act::Close => self.meta.sidebar_open = false,
            }
        }
        let _ = ctx;
    }
}

pub fn ellipsize(ui: &Ui, s: &str, font: FontId, max_w: f32) -> String {
    if text_size(ui, s, font.clone()).x <= max_w {
        return s.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let t: String = chars[..mid].iter().collect::<String>() + "…";
        if text_size(ui, &t, font.clone()).x <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    chars[..lo].iter().collect::<String>() + "…"
}
