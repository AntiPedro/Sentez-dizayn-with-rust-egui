//! Sağ kod paneli: dosya sekmeleri, renklendirilmiş kod, kaydet/kopyala ve yerel çalıştırma (python/node/bash).
use crate::app::*;
use crate::codeblocks::*;
use crate::highlight::code_job;
use crate::model::*;
use crate::theme::*;
use crate::ui::*;
use egui::text::LayoutJob;
use egui::*;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::sync::Arc;

fn runner(f: &CodeFile) -> Option<(&'static str, Vec<&'static str>)> {
    let ext = f.path.rsplit('.').next().unwrap_or("").to_lowercase();
    match ext.as_str() {
        "py" => Some(if cfg!(windows) { ("python", vec!["-u"]) } else { ("python3", vec!["-u"]) }),
        "js" | "mjs" => Some(("node", vec![])),
        "sh" => Some(("bash", vec![])),
        _ => None,
    }
}

impl App {
    fn run_file(&mut self, ctx: &Context, f: &CodeFile) {
        let Some((cmd, args)) = runner(f) else { return };
        let dir = std::env::temp_dir().join(format!("sentez-run-{}", uid()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(&f.name);
        if std::fs::write(&path, &f.code).is_err() {
            return;
        }
        let (tx, rx) = channel::<String>();
        self.run = RunState { running: true, output: String::new(), rx: Some(rx), code: None };
        let ctx = ctx.clone();
        let cmd = cmd.to_string();
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        std::thread::spawn(move || {
            let child = Command::new(&cmd).args(&args).arg(&path).current_dir(&dir).stdout(Stdio::piped()).stderr(Stdio::piped()).stdin(Stdio::null()).spawn();
            let mut child = match child {
                Ok(c) => c,
                Err(e) => {
                    let _ = tx.send(format!("'{cmd}' başlatılamadı: {e}\n"));
                    let _ = tx.send("\u{0}EXIT:-1".into());
                    ctx.request_repaint();
                    return;
                }
            };
            let mut handles = vec![];
            if let Some(o) = child.stdout.take() {
                let tx = tx.clone();
                let ctx = ctx.clone();
                handles.push(std::thread::spawn(move || {
                    for l in BufReader::new(o).lines().map_while(Result::ok) {
                        let _ = tx.send(format!("{l}\n"));
                        ctx.request_repaint();
                    }
                }));
            }
            if let Some(o) = child.stderr.take() {
                let tx = tx.clone();
                let ctx = ctx.clone();
                handles.push(std::thread::spawn(move || {
                    for l in BufReader::new(o).lines().map_while(Result::ok) {
                        let _ = tx.send(format!("{l}\n"));
                        ctx.request_repaint();
                    }
                }));
            }
            let start = std::time::Instant::now();
            let code = loop {
                match child.try_wait() {
                    Ok(Some(s)) => break s.code().unwrap_or(-1),
                    Ok(None) => {
                        if start.elapsed().as_secs() > 30 {
                            let _ = child.kill();
                            let _ = tx.send("⏱ 30 sn zaman aşımı: süreç sonlandırıldı.\n".into());
                            break -1;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(40));
                    }
                    Err(_) => break -1,
                }
            };
            for h in handles {
                let _ = h.join();
            }
            let _ = tx.send(format!("\u{0}EXIT:{code}"));
            ctx.request_repaint();
            let _ = std::fs::remove_dir_all(&dir);
        });
    }

    pub fn draw_code_panel(&mut self, ctx: &Context) {
        if !(self.panel.is_some() || self.meta.panel_on) {
            return;
        }
        let p = self.pal;
        // çalıştırma çıktısı
        if let Some(rx) = &self.run.rx {
            while let Ok(s) = rx.try_recv() {
                if let Some(c) = s.strip_prefix("\u{0}EXIT:") {
                    self.run.running = false;
                    self.run.code = c.parse().ok();
                } else {
                    self.run.output.push_str(&s);
                }
            }
        }
        // Ayrıştırma sonucu mesaj önbelleğinden gelir; her karede kod bloklarını yeniden çıkarmayız.
        let mut streaming = false;
        let mut msg_id: Option<String> = None;
        let mut parsed: Option<std::rc::Rc<crate::markdown::Parsed>> = None;
        if let Some((mid, _)) = &self.panel {
            let m = self.active.as_ref().and_then(|id| self.convs.iter().find(|c| &c.id == id)).and_then(|c| c.messages.iter().find(|m| &m.id == mid));
            if let Some(m) = m {
                let st = m.status == Status::Streaming;
                let pr = self.md.get(&m.id, &m.content, st);
                streaming = st && pr.open_fence();
                msg_id = Some(mid.clone());
                parsed = Some(pr);
            }
        }
        let files: &[CodeFile] = parsed.as_ref().map(|p| p.files()).unwrap_or(&[]);
        let idx = self.panel.as_ref().map(|p| p.1.min(files.len().saturating_sub(1))).unwrap_or(0);
        let dark = self.applied_dark.unwrap_or(false);
        let mut close = false;
        let mut set_file: Option<usize> = None;
        let mut want_run: Option<CodeFile> = None;
        let resp = SidePanel::right("code_panel")
            .resizable(true)
            .default_width(self.meta.panel_width)
            .width_range(340.0..=(ctx.screen_rect().width() * 0.75).max(400.0))
            .show_separator_line(false)
            .frame(Frame::new().fill(p.bg).stroke(Stroke::new(1.0_f32, p.line)))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let has = !files.is_empty();
                // Başlık
                ui.allocate_ui_with_layout(vec2(ui.available_width(), 56.0), Layout::left_to_right(Align::Center), |ui| {
                    ui.add_space(12.0);
                    let mut files_tab = self.panel_tab_files || !has;
                    if has {
                        let mut v = files_tab;
                        if segmented(ui, &p, &mut v, &[(false, "Kod"), (true, "Dosyalar")]) {
                            self.panel_tab_files = v;
                            files_tab = v;
                        }
                    } else {
                        let (r, _) = ui.allocate_exact_size(vec2(112.0, 34.0), Sense::hover());
                        ui.painter().rect_filled(r, cr(12.0), p.surface);
                        paint_icon(ui, Rect::from_center_size(pos2(r.left() + 20.0, r.center().y), Vec2::splat(15.0)), "folder-open", p.fg);
                        ui.painter().text(pos2(r.left() + 38.0, r.center().y), Align2::LEFT_CENTER, "Dosyalar", font_m(13.0), p.fg);
                    }
                    let _ = files_tab;
                    if streaming {
                        ui.add_space(10.0);
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                        spinner(ui, r, p.muted);
                        ui.add_space(6.0);
                        ui.label(rt("Yazılıyor…", font(12.0), p.muted));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(10.0);
                        if icon_btn_sq(ui, &p, "x", 32.0, 17.0, 10.0, false, false).on_hover_text("Paneli kapat").clicked() {
                            close = true;
                        }
                        if has {
                            let f = &files[idx];
                            if icon_btn_sq(ui, &p, "download", 32.0, 17.0, 10.0, false, false).on_hover_text("İndir").clicked() {
                                App::save_as(f.name.clone(), f.code.clone().into_bytes());
                            }
                            let done = self.copied.as_ref().map(|c| c.0 == "panel").unwrap_or(false);
                            if icon_btn_sq(ui, &p, if done { "check" } else { "copy" }, 32.0, 17.0, 10.0, false, false).on_hover_text("Kodu kopyala").clicked() {
                                let code = f.code.clone();
                                self.copy(ctx, "panel", &code);
                            }
                            if runner(f).is_some() && !streaming {
                                ui.add_space(4.0);
                                if button(ui, "Çalıştır", Some("play"), font_m(13.0), BtnStyle { bg: p.fg, fg: p.bg, border: None, hover_bg: Pal::alpha(p.fg, 225), radius: 8.0 }, 10.0, 32.0, !self.run.running).clicked() {
                                    want_run = Some(f.clone());
                                }
                            }
                        }
                    });
                });
                hline(ui, p.line);

                if !has {
                    ui.add_space(80.0);
                    ui.vertical_centered(|ui| {
                        icon(ui, "folder-archive", 28.0, p.muted);
                        ui.add_space(10.0);
                        ui.label(rt("Henüz dosya yok", font_m(14.0), p.fg));
                        ui.add_space(4.0);
                        ui.label(rt("Sentez kod yazdığında dosyalar burada görünür.", font(13.0), p.muted));
                    });
                    return;
                }
                if self.panel_tab_files {
                    ScrollArea::vertical().id_salt("panel_files").auto_shrink([false, false]).show(ui, |ui| {
                        ui.add_space(12.0);
                        for (i, f) in files.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.add_space(12.0);
                                let w = ui.available_width() - 12.0;
                                let (rect, resp) = ui.allocate_exact_size(vec2(w, 60.0), Sense::click());
                                let resp = hand(resp);
                                ui.painter().rect_filled(rect, cr(16.0), if resp.hovered() { p.hover } else { p.side });
                                ui.painter().rect_stroke(rect, cr(16.0), Stroke::new(1.0_f32, if i == idx { Pal::alpha(p.fg, 100) } else { p.line }), StrokeKind::Inside);
                                paint_icon(ui, Rect::from_center_size(pos2(rect.left() + 28.0, rect.center().y), Vec2::splat(18.0)), "file-code", p.fg);
                                ui.painter().text(pos2(rect.left() + 52.0, rect.center().y - 8.0), Align2::LEFT_CENTER, &f.path, font_m(14.0), p.fg);
                                ui.painter().text(pos2(rect.left() + 52.0, rect.center().y + 10.0), Align2::LEFT_CENTER, format!("{} · {} satır", lang_label(&f.lang), f.code.split('\n').count()), font(12.0), p.muted);
                                if resp.clicked() {
                                    set_file = Some(i);
                                    self.panel_tab_files = false;
                                }
                            });
                            ui.add_space(8.0);
                        }
                    });
                    return;
                }

                // Dosya çipleri
                ui.allocate_ui_with_layout(vec2(ui.available_width(), 44.0), Layout::left_to_right(Align::Center), |ui| {
                    ui.add_space(12.0);
                    ScrollArea::horizontal().id_salt("panel_chips").auto_shrink([true, true]).max_width(ui.available_width() - 130.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            for (i, f) in files.iter().enumerate() {
                                let on = i == idx;
                                let label = format!("{}  ·  {}", f.path, f.lang);
                                let tw = text_size(ui, &label, font(12.0)).x;
                                let (r, resp) = ui.allocate_exact_size(vec2(tw + 20.0, 28.0), Sense::click());
                                let resp = hand(resp);
                                if on {
                                    ui.painter().rect_filled(r, cr(8.0), p.ink);
                                } else if resp.hovered() {
                                    ui.painter().rect_filled(r, cr(8.0), p.hover);
                                }
                                ui.painter().text(r.center(), Align2::CENTER_CENTER, label, font(12.0), if on { p.ink_fg } else { p.fg });
                                if resp.clicked() {
                                    set_file = Some(i);
                                }
                            }
                        });
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(12.0);
                        let wrap = self.panel_wrap;
                        let tw = text_size(ui, "Satırları kaydır", font(12.0)).x + 20.0;
                        let (r, resp) = ui.allocate_exact_size(vec2(tw, 28.0), Sense::click());
                        let resp = hand(resp);
                        if resp.hovered() {
                            ui.painter().rect_filled(r, cr(8.0), p.hover);
                        }
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, "Satırları kaydır", font(12.0), if wrap { p.fg } else { p.muted });
                        if resp.clicked() {
                            self.panel_wrap = !self.panel_wrap;
                        }
                    });
                });
                hline(ui, p.line);

                let f = &files[idx];
                let show_run = self.run.running || !self.run.output.is_empty() || self.run.code.is_some();
                let footer_h = 28.0;
                let run_h = if show_run { (ui.available_height() * 0.38).max(120.0) } else { 0.0 };
                let code_h = (ui.available_height() - footer_h - run_h).max(60.0);
                let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), code_h), Sense::hover());
                ui.painter().rect_filled(area, 0.0, p.side);
                let mut child = ui.new_child(UiBuilder::new().max_rect(area).layout(Layout::top_down(Align::Min)));
                child.set_clip_rect(area);
                let wrap = self.panel_wrap;
                let sa = if wrap { ScrollArea::vertical() } else { ScrollArea::both() };
                sa.id_salt(("panel_code", idx)).auto_shrink([false, false]).stick_to_bottom(streaming).show(&mut child, |ui| {
                    Frame::new().inner_margin(Margin::same(16)).show(ui, |ui| {
                        let width = if wrap { Some(ui.available_width()) } else { None };
                        // Renklendirilmiş metin görevi yalnızca kod/dil/tema/genişlik değişince yeniden üretilir
                        let mut hs = std::collections::hash_map::DefaultHasher::new();
                        (&f.code, &f.lang, dark, width.map(|w| w.round() as i32)).hash(&mut hs);
                        let key = hs.finish();
                        let cached = self.code_job.as_ref().filter(|(k, _)| *k == key).map(|(_, j)| j.clone());
                        let job = match cached {
                            Some(j) => j,
                            None => {
                                let j = Arc::new(code_job(&f.code, &f.lang, &p, 13.0, width));
                                self.code_job = Some((key, j.clone()));
                                j
                            }
                        };
                        ui.add(Label::new(LayoutJob::clone(&job)).selectable(true).wrap_mode(if wrap { TextWrapMode::Wrap } else { TextWrapMode::Extend }));
                    });
                });
                if show_run {
                    let (rr, _) = ui.allocate_exact_size(vec2(ui.available_width(), run_h), Sense::hover());
                    ui.painter().rect_filled(rr, 0.0, Color32::from_rgb(0x0d, 0x0d, 0x0d));
                    ui.painter().line_segment([rr.left_top(), rr.right_top()], Stroke::new(1.0_f32, p.line));
                    let mut c = ui.new_child(UiBuilder::new().max_rect(rr.shrink(10.0)).layout(Layout::top_down(Align::Min)));
                    c.set_clip_rect(rr);
                    c.horizontal(|ui| {
                        ui.label(rt("ÇIKTI", font_m(11.0), Color32::from_rgb(0x8a, 0x8a, 0x8a)));
                        if self.run.running {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                            spinner(ui, r, Color32::from_rgb(0x8a, 0x8a, 0x8a));
                        } else if let Some(code) = self.run.code {
                            ui.label(rt(format!("çıkış kodu {code}"), font(11.0), if code == 0 { Color32::from_rgb(0x7e, 0xe7, 0x87) } else { Color32::from_rgb(0xff, 0x7b, 0x72) }));
                        }
                    });
                    ScrollArea::vertical().id_salt("run_out").stick_to_bottom(true).auto_shrink([false, false]).show(&mut c, |ui| {
                        ui.add(Label::new(rt(if self.run.output.is_empty() && !self.run.running { "(çıktı yok)".to_string() } else { self.run.output.clone() }, mono(12.0), Color32::from_rgb(0xe5, 0xe5, 0xe5))).wrap());
                    });
                }
                // Alt bilgi
                hline(ui, p.line);
                ui.allocate_ui_with_layout(vec2(ui.available_width(), footer_h - 1.0), Layout::left_to_right(Align::Center), |ui| {
                    ui.add_space(16.0);
                    ui.label(rt(format!("{} satır · {}", f.code.split('\n').count(), lang_label(&f.lang)), font(11.0), p.muted));
                });
            });
        let w = resp.response.rect.width();
        if (w - self.meta.panel_width).abs() > 0.5 {
            self.meta.panel_width = w;
        }
        if let Some(i) = set_file {
            if let Some(mid) = msg_id.clone() {
                self.panel = Some((mid, i));
            }
        }
        if let Some(f) = want_run {
            self.run_file(ctx, &f);
        }
        if close {
            if let Some((id, _)) = self.panel.take() {
                self.panel_dismissed.insert(id);
            }
            self.meta.panel_on = false;
        }
    }
}
