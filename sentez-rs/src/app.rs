//! Uygulama durumu ve sohbet mantığı (gönder, durdur, yeniden üret, dallar, kalıcılık).
use crate::api::{self, ChatReq, Ev, Kind};
use crate::codeblocks::extract_code_blocks;
use crate::markdown::MdCache;
use egui::text::LayoutJob;
use crate::mock;
use crate::model::*;
use crate::models::{self, ApiModel};
use crate::theme::{self, Pal};
use base64::Engine;
use egui::{Context, Rect};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

pub struct Stream {
    pub msg_id: String,
    pub cancel: Arc<AtomicBool>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SettingsTab {
    General,
    Appearance,
    Instructions,
    Usage,
    Api,
    Data,
    About,
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ModelStatus {
    Loading,
    Ok,
    Error,
}

#[derive(Clone, PartialEq)]
pub enum KeyTest {
    Idle,
    Testing,
    Ok,
    Fail(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sub {
    Model,
    Effort,
}

pub struct RunState {
    pub running: bool,
    pub output: String,
    pub rx: Option<Receiver<String>>,
    pub code: Option<i32>,
}

pub struct App {
    pub settings: Settings,
    pub meta: Meta,
    pub convs: Vec<Conversation>,
    pub active: Option<String>,
    pub pal: Pal,
    pub models: Vec<ApiModel>,
    pub models_status: ModelStatus,
    pub tx: Sender<Ev>,
    pub rx: Receiver<Ev>,
    pub streams: HashMap<String, Stream>,
    pub pending_folder: Option<String>,
    pub last_text_model: String,

    // oluşturucu (composer)
    pub input: String,
    pub files: Vec<Attachment>,
    pub notice: Option<(String, f64)>,
    pub pick_rx: Receiver<Vec<(String, Vec<u8>)>>,
    pub pick_tx: Sender<Vec<(String, Vec<u8>)>>,
    pub focus_input: bool,

    // arayüz durumu
    pub plus_menu: bool,
    pub model_menu: bool,
    pub model_sub: Option<Sub>,
    pub export_menu: bool,
    pub conv_menu: Option<(String, Rect)>,
    pub renaming: Option<(String, String)>,
    pub confirm_del: Option<String>,
    pub creating_folder: Option<Option<String>>,
    pub folder_name: String,
    pub renaming_folder: Option<(String, String)>,
    pub confirm_folder: Option<String>,
    pub search_open: bool,
    pub search_q: String,
    pub search_filter: String,
    pub search_cursor: usize,
    pub settings_open: bool,
    pub settings_tab: SettingsTab,
    pub settings_q: String,
    pub key_test: KeyTest,
    pub show_key: bool,
    pub confirm_delete_all: bool,
    pub edit: Option<(String, String)>,
    pub jump_bottom: bool,

    // kod paneli
    pub panel: Option<(String, usize)>,
    pub panel_dismissed: HashSet<String>,
    pub panel_tab_files: bool,
    pub panel_wrap: bool,
    pub run: RunState,
    pub copied: Option<(String, f64)>,

    // kalıcılık
    pub dirty_ids: HashSet<String>,
    pub deleted_ids: HashSet<String>,
    pub saver: Saver,
    pub last_save: f64,
    pub saved_settings: Settings,
    pub saved_meta: Meta,
    pub applied_dark: Option<bool>,
    pub applied_zoom: f32,

    // performans önbellekleri
    pub last_title: String,
    pub md: MdCache,
    /// mesaj kimliği -> (yerleşim anahtarı, ölçülen yükseklik); ekran dışı mesajlar çizilmeden atlanır
    pub heights: HashMap<String, (u64, f32)>,
    pub heights_conv: Option<String>,
    pub last_scroll_y: f32,
    /// Mesaj listesinin son ölçülen toplam yüksekliği (kaydırma çubuğu tutarlılığı testi için)
    pub content_h: f32,
    /// Son karede çizilmeden atlanan mesaj sayısı
    pub culled: usize,
    pub forget_images: bool,
    pub code_job: Option<(u64, Arc<LayoutJob>)>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::with_ctx(&cc.egui_ctx)
    }

    pub fn with_ctx(ctx: &Context) -> Self {
        egui_extras::install_image_loaders(ctx);
        theme::setup_fonts(ctx);
        let settings: Settings = load("settings.json");
        let meta: Meta = load("meta.json");
        let mut convs: Vec<Conversation> = load_chats();
        if !cfg!(test) {
            gc_blobs(&convs);
        }
        // Yarım kalmış akışlar durdurulmuş sayılır
        for c in &mut convs {
            for m in &mut c.messages {
                if m.status == Status::Streaming {
                    m.status = Status::Stopped;
                    m.searching = false;
                }
            }
        }
        let (tx, rx) = channel();
        let (pick_tx, pick_rx) = channel();
        let mut app = App {
            pal: Pal::new(false),
            models: if settings.api_provider == Provider::Nvidia { models::nim_models() } else { models::fallback_models() },
            models_status: ModelStatus::Loading,
            last_text_model: meta.model.clone(),
            settings,
            meta,
            convs,
            active: None,
            tx,
            rx,
            streams: HashMap::new(),
            pending_folder: None,
            input: String::new(),
            files: vec![],
            notice: None,
            pick_rx,
            pick_tx,
            focus_input: true,
            plus_menu: false,
            model_menu: false,
            model_sub: None,
            export_menu: false,
            conv_menu: None,
            renaming: None,
            confirm_del: None,
            creating_folder: None,
            folder_name: String::new(),
            renaming_folder: None,
            confirm_folder: None,
            search_open: false,
            search_q: String::new(),
            search_filter: "all".into(),
            search_cursor: 0,
            settings_open: false,
            settings_tab: SettingsTab::General,
            settings_q: String::new(),
            key_test: KeyTest::Idle,
            show_key: false,
            confirm_delete_all: false,
            edit: None,
            jump_bottom: false,
            panel: None,
            panel_dismissed: HashSet::new(),
            panel_tab_files: false,
            panel_wrap: false,
            run: RunState { running: false, output: String::new(), rx: None, code: None },
            copied: None,
            dirty_ids: HashSet::new(),
            deleted_ids: HashSet::new(),
            saver: Saver::new(),
            last_save: 0.0,
            saved_settings: Settings::default(),
            saved_meta: Meta::default(),
            applied_dark: None,
            applied_zoom: 0.0,
            last_title: String::new(),
            md: MdCache::default(),
            heights: HashMap::new(),
            heights_conv: None,
            last_scroll_y: 0.0,
            content_h: 0.0,
            culled: 0,
            forget_images: false,
            code_job: None,
        };
        app.saved_settings = app.settings.clone();
        app.saved_meta = app.meta.clone();
        app.refresh_models(ctx);
        app
    }

    /* ───────────── yardımcılar ───────────── */

    pub fn refresh_models(&mut self, ctx: &Context) {
        match self.settings.api_provider {
            Provider::Nvidia => {
                self.models = models::nim_models();
                self.models_status = ModelStatus::Ok;
            }
            Provider::Sentez => {
                if !self.models.iter().any(|m| m.image) {
                    self.models = models::fallback_models();
                }
                self.models_status = ModelStatus::Loading;
                api::spawn_models(ctx.clone(), self.tx.clone(), Provider::Sentez);
            }
        }
    }

    pub fn model_id(&self) -> String {
        if self.models.iter().any(|m| m.id == self.meta.model) {
            return self.meta.model.clone();
        }
        self.models.iter().find(|m| !m.image).or(self.models.first()).map(|m| m.id.clone()).unwrap_or_else(|| self.meta.model.clone())
    }
    pub fn is_image(&self) -> bool {
        let id = self.model_id();
        self.models.iter().find(|m| m.id == id).map(|m| m.image).unwrap_or(false)
    }
    pub fn image_model(&self) -> Option<&ApiModel> {
        self.models.iter().find(|m| m.image)
    }
    pub fn set_image_mode(&mut self, on: bool) {
        if on {
            if let Some(m) = self.image_model().cloned() {
                self.meta.model = m.id;
            }
        } else {
            let back = self
                .models
                .iter()
                .find(|m| m.id == self.last_text_model && !m.image)
                .or_else(|| self.models.iter().find(|m| !m.image))
                .map(|m| m.id.clone());
            if let Some(b) = back {
                self.meta.model = b;
            }
        }
    }

    pub fn conv(&self, id: &str) -> Option<&Conversation> {
        self.convs.iter().find(|c| c.id == id)
    }
    /// Değiştirilebilir erişim: sohbeti otomatik olarak "kaydedilecek" diye işaretler.
    pub fn conv_mut(&mut self, id: &str) -> Option<&mut Conversation> {
        let found = self.convs.iter_mut().find(|c| c.id == id);
        if found.is_some() {
            self.dirty_ids.insert(id.to_string());
        }
        found
    }
    pub fn active_conv(&self) -> Option<&Conversation> {
        self.active.as_ref().and_then(|id| self.conv(id))
    }
    pub fn active_streaming(&self) -> bool {
        self.active.as_ref().map(|id| self.streams.contains_key(id)).unwrap_or(false)
    }
    pub fn live(&self) -> bool {
        !self.settings.key().is_empty()
    }

    pub fn is_dark(&self, ctx: &Context) -> bool {
        match self.settings.theme {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => ctx.input(|i| i.raw.system_theme).map(|t| t == egui::Theme::Dark).unwrap_or(false),
        }
    }

    pub fn notify(&mut self, ctx: &Context, code: &str) {
        self.notice = Some((code.to_string(), ctx.input(|i| i.time) + 4.5));
    }

    pub fn copy(&mut self, ctx: &Context, id: &str, text: &str) {
        ctx.copy_text(text.to_string());
        self.copied = Some((id.to_string(), ctx.input(|i| i.time) + 1.6));
    }

    /* ───────────── sohbet yönetimi ───────────── */

    pub fn new_chat(&mut self, folder: Option<String>) {
        self.forget_images = true;
        self.active = None;
        self.pending_folder = folder;
        self.input.clear();
        self.files.clear();
        self.focus_input = true;
        self.panel = None;
    }

    pub fn select(&mut self, id: &str) {
        self.forget_images = true;
        self.active = Some(id.to_string());
        self.pending_folder = None;
        self.edit = None;
        self.focus_input = true;
        self.jump_bottom = true;
        self.panel = None;
        // panel açıksa son kod mesajına bağla
        if self.meta.panel_on {
            if let Some(c) = self.conv(id) {
                for m in c.messages.iter().rev() {
                    if m.role == Role::Assistant && !extract_code_blocks(&m.content).is_empty() {
                        self.panel = Some((m.id.clone(), 0));
                        break;
                    }
                }
            }
        }
    }

    pub fn delete_conv(&mut self, id: &str) {
        if let Some(s) = self.streams.remove(id) {
            s.cancel.store(true, Ordering::Relaxed);
        }
        self.convs.retain(|c| c.id != id);
        if self.active.as_deref() == Some(id) {
            self.active = None;
            self.forget_images = true;
        }
        self.dirty_ids.remove(id);
        self.deleted_ids.insert(id.to_string());
    }

    pub fn toggle_pin(&mut self, id: &str) {
        if let Some(c) = self.conv_mut(id) {
            c.pinned = !c.pinned;
        }
    }

    pub fn move_to_folder(&mut self, id: &str, folder: Option<String>) {
        if let Some(c) = self.conv_mut(id) {
            c.folder_id = folder;
        }
    }

    pub fn rename_conv(&mut self, id: &str, title: &str) {
        let t = title.trim();
        if t.is_empty() {
            return;
        }
        if let Some(c) = self.conv_mut(id) {
            c.title = t.chars().take(80).collect();
        }
    }

    pub fn add_folder(&mut self, name: &str) -> Option<String> {
        let n = name.trim();
        if n.is_empty() {
            return None;
        }
        let id = uid();
        self.meta.folders.push(Folder { id: id.clone(), name: n.chars().take(40).collect(), created_at: now_ms() });
        Some(id)
    }

    pub fn delete_folder(&mut self, id: &str) {
        self.meta.folders.retain(|f| f.id != id);
        for c in &mut self.convs {
            if c.folder_id.as_deref() == Some(id) {
                c.folder_id = None;
                self.dirty_ids.insert(c.id.clone());
            }
        }
        if self.pending_folder.as_deref() == Some(id) {
            self.pending_folder = None;
        }
    }

    pub fn delete_all(&mut self) {
        for (_, s) in self.streams.drain() {
            s.cancel.store(true, Ordering::Relaxed);
        }
        for c in self.convs.drain(..) {
            self.deleted_ids.insert(c.id);
        }
        self.dirty_ids.clear();
        self.active = None;
        self.panel = None;
        self.forget_images = true;
    }

    /* ───────────── gönder / üret ───────────── */

    pub fn send(&mut self, ctx: &Context, text: String, atts: Vec<Attachment>) {
        let text = text.trim().to_string();
        if (text.is_empty() && atts.is_empty()) || self.active_streaming() {
            return;
        }
        let id = match self.active.clone() {
            Some(id) if self.conv(&id).is_some() => id,
            _ => {
                let id = uid();
                self.convs.push(Conversation {
                    id: id.clone(),
                    title: UNTITLED.into(),
                    created_at: now_ms(),
                    updated_at: now_ms(),
                    folder_id: self.pending_folder.take(),
                    ..Default::default()
                });
                self.active = Some(id.clone());
                id
            }
        };
        let mut um = Message::new(Role::User, text.clone());
        um.attachments = atts;
        let title = make_title(&text);
        if let Some(c) = self.conv_mut(&id) {
            if c.title == UNTITLED && c.messages.is_empty() {
                if let Some(t) = title {
                    c.title = t;
                }
            }
            c.messages.push(um);
            c.updated_at = now_ms();
        }
        self.jump_bottom = true;
        self.generate(ctx, &id);
    }

    pub fn generate(&mut self, ctx: &Context, conv_id: &str) {
        let model_id = self.model_id();
        let is_image = self.is_image();
        if !is_image {
            self.last_text_model = model_id.clone();
        }
        let Some(conv) = self.conv(conv_id) else { return };
        let history: Vec<Message> = conv.messages.clone();
        let last_user = history.iter().rev().find(|m| m.role == Role::User).cloned();
        let prompt = last_user.as_ref().map(|m| m.content.clone()).unwrap_or_default();
        let atts = last_user.as_ref().map(|m| m.attachments.clone()).unwrap_or_default();

        let mut am = Message::new(Role::Assistant, String::new());
        am.status = Status::Streaming;
        am.model = Some(model_id.clone());
        let msg_id = am.id.clone();
        if let Some(c) = self.conv_mut(conv_id) {
            c.messages.push(am);
            c.updated_at = now_ms();
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.streams.insert(conv_id.to_string(), Stream { msg_id: msg_id.clone(), cancel: cancel.clone() });

        let key = self.settings.key();
        let web = self.meta.web_search && !is_image;
        let tokens_in: u64 = history.iter().map(|m| est_tokens(&m.content)).sum();
        self.record_usage(tokens_in, 0, 0, false);
        if key.is_empty() {
            let reply = mock::build_reply(&prompt, &atts, &model_id, is_image, &self.settings.user_name, self.meta.effort);
            api::spawn_demo(ctx.clone(), self.tx.clone(), conv_id.to_string(), msg_id, reply, self.settings.speed, web, cancel);
        } else if is_image {
            api::spawn_image(ctx.clone(), self.tx.clone(), conv_id.to_string(), msg_id, key, self.settings.api_provider, model_id, prompt, cancel);
        } else {
            let req = ChatReq {
                key,
                provider: self.settings.api_provider,
                model: model_id,
                history,
                system_prompt: self.settings.system_prompt.clone(),
                user_name: self.settings.user_name.clone(),
                effort: self.meta.effort,
                web_query: if web { Some(prompt) } else { None },
            };
            api::spawn_chat(ctx.clone(), self.tx.clone(), conv_id.to_string(), msg_id, req, cancel);
        }
    }

    pub fn stop(&mut self) {
        let Some(id) = self.active.clone() else { return };
        if let Some(s) = self.streams.remove(&id) {
            s.cancel.store(true, Ordering::Relaxed);
            if let Some(c) = self.conv_mut(&id) {
                if let Some(pos) = c.messages.iter().position(|m| m.id == s.msg_id) {
                    let m = &mut c.messages[pos];
                    m.searching = false;
                    if m.content.is_empty() && m.image.is_none() && m.reasoning.as_deref().unwrap_or("").is_empty() {
                        c.messages.remove(pos);
                    } else {
                        m.status = Status::Stopped;
                    }
                }
            }
        }
    }

    pub fn record_usage(&mut self, tin: u64, tout: u64, msgs: u32, image: bool) {
        let d = self.meta.usage.entry(day_key()).or_default();
        d.tokens_in += tin;
        d.tokens_out += tout;
        d.msgs += msgs;
        if image {
            d.images += 1;
        }
    }

    /* ───────────── dallar ───────────── */

    fn fork_key(conv: &Conversation, idx: usize) -> String {
        if idx == 0 {
            "root".into()
        } else {
            conv.messages[idx - 1].id.clone()
        }
    }

    /// idx'ten itibaren olan kuyruğu eski sürüm olarak saklar ve yeni (boş) bir dal açar.
    fn branch_off(conv: &mut Conversation, idx: usize) {
        let key = Self::fork_key(conv, idx);
        let tail = conv.messages.split_off(idx);
        let fork = conv.forks.entry(key).or_default();
        if fork.variants.is_empty() {
            fork.variants.push(tail);
        } else {
            let cur = fork.current.min(fork.variants.len() - 1);
            fork.variants[cur] = tail;
        }
        fork.variants.push(vec![]);
        fork.current = fork.variants.len() - 1;
    }

    pub fn switch_branch(&mut self, key: &str, target: usize) {
        let Some(id) = self.active.clone() else { return };
        if self.streams.contains_key(&id) {
            return;
        }
        let Some(c) = self.conv_mut(&id) else { return };
        let idx = if key == "root" { 0 } else { c.messages.iter().position(|m| m.id == key).map(|i| i + 1).unwrap_or(0) };
        let Some(fork) = c.forks.get(key).cloned() else { return };
        if target >= fork.variants.len() {
            return;
        }
        let tail = c.messages.split_off(idx.min(c.messages.len()));
        let mut fork = fork;
        let cur = fork.current.min(fork.variants.len() - 1);
        fork.variants[cur] = tail;
        c.messages.extend(fork.variants[target].clone());
        fork.current = target;
        c.forks.insert(key.to_string(), fork);
    }

    pub fn edit_and_resend(&mut self, ctx: &Context, msg_id: &str, text: String) {
        let Some(id) = self.active.clone() else { return };
        if self.streams.contains_key(&id) || text.trim().is_empty() {
            return;
        }
        let Some(c) = self.conv_mut(&id) else { return };
        let Some(idx) = c.messages.iter().position(|m| m.id == msg_id) else { return };
        let atts = c.messages[idx].attachments.clone();
        Self::branch_off(c, idx);
        let mut um = Message::new(Role::User, text.trim().to_string());
        um.attachments = atts;
        c.messages.push(um);
        c.updated_at = now_ms();
        self.jump_bottom = true;
        self.generate(ctx, &id);
    }

    pub fn regenerate(&mut self, ctx: &Context, msg_id: &str) {
        let Some(id) = self.active.clone() else { return };
        if self.streams.contains_key(&id) {
            return;
        }
        let Some(c) = self.conv_mut(&id) else { return };
        let Some(idx) = c.messages.iter().position(|m| m.id == msg_id) else { return };
        if idx == 0 {
            return;
        }
        Self::branch_off(c, idx);
        self.jump_bottom = true;
        self.generate(ctx, &id);
    }

    /* ───────────── olaylar ───────────── */

    pub fn handle_events(&mut self, ctx: &Context) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev.kind {
                Kind::Models(list) => {
                    if self.settings.api_provider == Provider::Sentez {
                        self.models = list;
                        self.models_status = ModelStatus::Ok;
                    }
                    continue;
                }
                Kind::KeyTest(r) => {
                    self.key_test = match r {
                        Ok(()) => KeyTest::Ok,
                        Err(c) => KeyTest::Fail(c),
                    };
                    continue;
                }
                _ => {}
            }
            let mut finished = false;
            let mut out_tokens = 0u64;
            let mut image = false;
            if let Some(c) = self.convs.iter_mut().find(|c| c.id == ev.conv) {
                if let Some(m) = c.messages.iter_mut().find(|m| m.id == ev.msg) {
                    match ev.kind {
                        Kind::Reasoning(s) => m.reasoning.get_or_insert_with(String::new).push_str(&s),
                        Kind::Content(s) => m.content.push_str(&s),
                        Kind::Sources(s) => m.sources = s,
                        Kind::Searching(b) => m.searching = b,
                        Kind::Image(s) => {
                            // base64 görseli RAM'de ve sohbet dosyasında tutma: diske al, referansı sakla
                            let s = if s.starts_with("data:") { externalize_data_url(&s).unwrap_or(s) } else { s };
                            m.image = Some(s);
                            image = true;
                        }
                        Kind::Done => {
                            m.status = Status::Done;
                            m.searching = false;
                            out_tokens = est_tokens(&m.content) + est_tokens(m.reasoning.as_deref().unwrap_or(""));
                            finished = true;
                        }
                        Kind::Err(code) => {
                            m.status = Status::Error;
                            m.error = Some(code);
                            m.searching = false;
                            finished = true;
                        }
                        _ => {}
                    }
                }
                c.updated_at = c.updated_at.max(now_ms() - 1);
            }
            self.dirty_ids.insert(ev.conv.clone());
            if finished {
                self.streams.remove(&ev.conv);
                self.record_usage(0, out_tokens, 1, image);
            }
            let _ = ctx;
        }
        // seçilen dosyalar
        while let Ok(list) = self.pick_rx.try_recv() {
            self.attach(ctx, list);
        }
    }

    /// Kod dosyası: yazılmaya başlayınca paneli aç
    pub fn auto_open_panel(&mut self) {
        let Some(c) = self.active.as_ref().and_then(|id| self.convs.iter().find(|c| &c.id == id)) else { return };
        let Some(m) = c.messages.last() else { return };
        if m.role != Role::Assistant || m.status != Status::Streaming {
            return;
        }
        if self.panel_dismissed.contains(&m.id) || self.panel.as_ref().map(|p| p.0 == m.id).unwrap_or(false) {
            return;
        }
        let parsed = self.md.get(&m.id, &m.content, true);
        let files = parsed.files();
        if !files.is_empty() && files[0].code.len() > 20 {
            self.panel = Some((m.id.clone(), 0));
        }
    }

    /* ───────────── dosya ekleme ───────────── */

    pub fn attach(&mut self, ctx: &Context, list: Vec<(String, Vec<u8>)>) {
        const MAX_FILES: usize = 5;
        const MAX_SIZE: usize = 10 * 1024 * 1024;
        let room = MAX_FILES.saturating_sub(self.files.len());
        if list.iter().any(|(_, b)| b.len() > MAX_SIZE) {
            self.notify(ctx, "file_too_large");
        } else if list.len() > room {
            self.notify(ctx, "file_too_many");
        }
        for (name, bytes) in list.into_iter().filter(|(_, b)| b.len() <= MAX_SIZE).take(room) {
            let lower = name.to_lowercase();
            let ext = lower.rsplit('.').next().unwrap_or("");
            let mime = match ext {
                "png" => "image/png",
                "jpg" | "jpeg" => "image/jpeg",
                "gif" => "image/gif",
                "webp" => "image/webp",
                "svg" => "image/svg+xml",
                "pdf" => "application/pdf",
                "zip" => "application/zip",
                _ => "text/plain",
            };
            let mut a = Attachment { id: uid(), name: name.clone(), mime: mime.into(), size: bytes.len() as u64, ..Default::default() };
            if mime.starts_with("image/") && mime != "image/svg+xml" && bytes.len() < 6_000_000 {
                // Görsel diske yazılır; bellekte yalnızca `blob:` referansı kalır
                a.data_url = blob_put(&bytes, mime).or_else(|| Some(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(&bytes))));
            } else if mime == "text/plain" {
                match String::from_utf8(bytes) {
                    Ok(t) => {
                        let truncated = t.chars().count() > 200_000;
                        a.text = Some(t.chars().take(200_000).collect());
                        a.truncated = truncated;
                    }
                    Err(_) => {
                        self.notify(ctx, "file_unsupported");
                        continue;
                    }
                }
            } else if mime == "image/svg+xml" {
                a.text = String::from_utf8(bytes).ok();
            } else {
                self.notify(ctx, "file_unsupported");
                continue;
            }
            self.files.push(a);
        }
    }

    pub fn pick_files(&self, ctx: &Context, images_only: bool) {
        let tx = self.pick_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let mut d = rfd::FileDialog::new();
            if images_only {
                d = d.add_filter("Görseller", &["png", "jpg", "jpeg", "gif", "webp"]);
            }
            if let Some(paths) = d.pick_files() {
                let list: Vec<(String, Vec<u8>)> = paths
                    .into_iter()
                    .filter_map(|p| {
                        let name = p.file_name()?.to_string_lossy().to_string();
                        Some((name, api::read_limited(&p, 11 * 1024 * 1024)?))
                    })
                    .collect();
                let _ = tx.send(list);
                ctx.request_repaint();
            }
        });
    }

    pub fn save_as(name: String, data: Vec<u8>) {
        std::thread::spawn(move || {
            if let Some(path) = rfd::FileDialog::new().set_file_name(&name).save_file() {
                let _ = std::fs::write(path, data);
            }
        });
    }

    /* ───────────── kalıcılık ───────────── */

    /// Kaydedilmemiş bir değişiklik var mı (kare zamanlayıcısı için).
    pub fn has_unsaved(&self) -> bool {
        !self.dirty_ids.is_empty() || !self.deleted_ids.is_empty() || self.settings != self.saved_settings || self.meta != self.saved_meta
    }

    /// Yalnızca değişen sohbetleri, arka plandaki yazıcıya gönderir.
    pub fn persist(&mut self, now: f64, force: bool) {
        if !force && now - self.last_save < 1.5 {
            return;
        }
        self.last_save = now;
        for id in self.deleted_ids.drain() {
            self.saver.remove(conv_path(&id));
        }
        for id in self.dirty_ids.drain() {
            if let Some(c) = self.convs.iter().find(|c| c.id == id) {
                self.saver.save(conv_path(&id), c);
            }
        }
        if self.settings != self.saved_settings {
            self.saver.save(data_dir().join("settings.json"), &self.settings);
            self.saved_settings = self.settings.clone();
        }
        if self.meta != self.saved_meta {
            self.saver.save(data_dir().join("meta.json"), &self.meta);
            self.saved_meta = self.meta.clone();
        }
    }
}
