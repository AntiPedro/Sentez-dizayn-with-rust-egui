//! Sentez — saf Rust + egui ile yazılmış yapay zeka sohbet arayüzü.
//! HTML, WebView ya da tarayıcı motoru yoktur; her piksel egui ile çizilir.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod app;
mod codeblocks;
mod highlight;
mod icon_data;
mod markdown;
mod mock;
mod model;
mod models;
mod theme;
mod ui;
mod view_chat;
mod view_overlays;
mod view_panel;
mod view_sidebar;

use app::App;
use eframe::egui;

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.frame(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.persist(0.0, true);
        self.saver.flush();
    }
}

impl App {
    pub fn frame(&mut self, ctx: &egui::Context) {
        // Tema ve yazı boyutu
        let dark = self.is_dark(ctx);
        if self.applied_dark != Some(dark) {
            self.pal = theme::Pal::new(dark);
            theme::apply(ctx, &self.pal);
            self.applied_dark = Some(dark);
        }
        let zoom = self.settings.font_size.zoom();
        if (self.applied_zoom - zoom).abs() > f32::EPSILON {
            ctx.set_zoom_factor(zoom);
            self.applied_zoom = zoom;
        }

        if std::mem::take(&mut self.forget_images) {
            view_chat::forget_shown_images(ctx);
            self.md.clear();
        }

        self.handle_events(ctx);
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if !dropped.is_empty() {
            let list: Vec<(String, Vec<u8>)> = dropped
                .into_iter()
                .filter_map(|f| {
                    if let Some(b) = f.bytes {
                        Some((f.name, b.to_vec()))
                    } else {
                        let p = f.path?;
                        Some((p.file_name()?.to_string_lossy().to_string(), api::read_limited(&p, 11 * 1024 * 1024)?))
                    }
                })
                .collect();
            self.attach(ctx, list);
        }

        // Kısayol: Ctrl/Cmd + K
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
            self.search_open = !self.search_open;
            self.search_q.clear();
            self.search_cursor = 0;
            self.search_filter = "all".into();
        }

        // Pencere başlığı
        let title = match self.active_conv() {
            Some(c) => format!("{} · Sentez", c.title),
            None => "Sentez — Yapay zeka sohbeti".to_string(),
        };
        // Başlık komutu her çağrıda yeniden çizim ister; yalnızca değişince gönder, yoksa boştayken bile sürekli çizilir.
        if self.last_title != title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }

        self.draw_sidebar(ctx);
        self.draw_code_panel(ctx);
        self.draw_main(ctx);
        self.draw_settings(ctx);
        self.draw_search(ctx);

        let now = ctx.input(|i| i.time);
        self.persist(now, false);
        self.md.sweep();
        // Kaydedilmemiş değişiklik kaldıysa (kayıt sıklığı sınırı yüzünden), bir sonraki kayıt anında kare iste
        if self.has_unsaved() {
            ctx.request_repaint_after(std::time::Duration::from_millis(1600));
        }
        if self.copied.is_some() || self.notice.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }
}

fn main() -> eframe::Result {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Sentez")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([480.0, 520.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native("Sentez", opts, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[cfg(test)]
mod smoke;
