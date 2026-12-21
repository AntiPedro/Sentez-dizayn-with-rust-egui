//! Veri tipleri, kalıcılık (JSON dosyaları) ve küçük yardımcılar.
use chrono::{Datelike, Local, TimeZone};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

pub fn uid() -> String {
    use rand::Rng;
    let mut r = rand::thread_rng();
    let a: u64 = r.gen();
    format!("{:x}{:x}", a, now_ms() & 0xffff)
}

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    #[default]
    User,
    Assistant,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Done,
    Streaming,
    Stopped,
    Error,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Attachment {
    pub id: String,
    pub name: String,
    pub mime: String,
    pub size: u64,
    /// Görseller için data URL (base64)
    #[serde(default)]
    pub data_url: Option<String>,
    /// Belgeden çıkarılan metin
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub truncated: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Source {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Message {
    pub id: String,
    pub role: Role,
    pub content: String,
    #[serde(default)]
    pub reasoning: Option<String>,
    /// data URL ya da http(s) adresi
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    pub created_at: i64,
    #[serde(default)]
    pub status: Status,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub sources: Vec<Source>,
    #[serde(default)]
    pub searching: bool,
}

impl Message {
    pub fn new(role: Role, content: String) -> Self {
        Message { id: uid(), role, content, created_at: now_ms(), ..Default::default() }
    }
}

/// Cevap dalları: bir noktadan sonraki alternatif mesaj dizileri.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Fork {
    pub variants: Vec<Vec<Message>>,
    pub current: usize,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Conversation {
    pub id: String,
    pub title: String,
    pub messages: Vec<Message>,
    pub created_at: i64,
    pub updated_at: i64,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub folder_id: Option<String>,
    #[serde(default)]
    pub forks: HashMap<String, Fork>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub created_at: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct UsageDay {
    pub msgs: u32,
    pub tokens_in: u64,
    pub tokens_out: u64,
    pub images: u32,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    Low,
    #[default]
    Medium,
    High,
}
impl Effort {
    pub fn label(self) -> &'static str {
        match self {
            Effort::Low => "Düşük",
            Effort::Medium => "Orta",
            Effort::High => "Yüksek",
        }
    }
    pub fn api(self) -> &'static str {
        match self {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
    System,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum FontSize {
    Sm,
    #[default]
    Md,
    Lg,
}
impl FontSize {
    pub fn zoom(self) -> f32 {
        match self {
            FontSize::Sm => 15.0 / 16.0,
            FontSize::Md => 1.0,
            FontSize::Lg => 17.5 / 16.0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Speed {
    Slow,
    #[default]
    Normal,
    Fast,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    #[default]
    Nvidia,
    Sentez,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub theme: ThemeMode,
    pub user_name: String,
    pub speed: Speed,
    pub reasoning_open: bool,
    pub api_key: String,
    pub api_provider: Provider,
    pub nim_key: String,
    pub system_prompt: String,
    pub font_size: FontSize,
    pub enter_to_send: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: ThemeMode::Light,
            user_name: String::new(),
            speed: Speed::Normal,
            reasoning_open: false,
            api_key: String::new(),
            api_provider: Provider::Nvidia,
            nim_key: String::new(),
            system_prompt: String::new(),
            font_size: FontSize::Md,
            enter_to_send: true,
        }
    }
}
impl Settings {
    pub fn key(&self) -> String {
        match self.api_provider {
            Provider::Nvidia => {
                let k = self.nim_key.trim();
                if k.is_empty() { std::env::var("NIM_API_KEY").unwrap_or_default().trim().to_string() } else { k.to_string() }
            }
            Provider::Sentez => {
                let k = self.api_key.trim();
                if k.is_empty() { std::env::var("SENTEZ_API_KEY").unwrap_or_default().trim().to_string() } else { k.to_string() }
            }
        }
    }
}

/// Arayüz tercihleri ve küçük durumlar.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Meta {
    pub model: String,
    pub effort: Effort,
    pub web_search: bool,
    pub folders: Vec<Folder>,
    pub usage: HashMap<String, UsageDay>,
    pub collapsed: HashMap<String, bool>,
    pub sidebar_open: bool,
    pub panel_on: bool,
    pub panel_width: f32,
}
impl Default for Meta {
    fn default() -> Self {
        Meta {
            model: "sentez-flow-1".into(),
            effort: Effort::Medium,
            web_search: false,
            folders: vec![],
            usage: HashMap::new(),
            collapsed: HashMap::new(),
            sidebar_open: true,
            panel_on: false,
            panel_width: 580.0,
        }
    }
}

pub fn data_dir() -> PathBuf {
    let d = dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("Sentez");
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn load<T: for<'de> Deserialize<'de> + Default>(name: &str) -> T {
    std::fs::read_to_string(data_dir().join(name))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save<T: Serialize>(name: &str, v: &T) {
    if let Ok(s) = serde_json::to_string(v) {
        let tmp = data_dir().join(format!("{name}.tmp"));
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(&tmp, data_dir().join(name));
        }
    }
}

pub fn day_key() -> String {
    day_key_ago(0)
}

pub fn day_key_ago(n: i64) -> String {
    let d = Local::now() - chrono::Duration::days(n);
    format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day())
}

pub fn group_label(ts: i64) -> &'static str {
    let now = Local::now().date_naive();
    let d = Local.timestamp_millis_opt(ts).single().map(|x| x.date_naive()).unwrap_or(now);
    let diff = (now - d).num_days();
    if diff <= 0 {
        "Bugün"
    } else if diff == 1 {
        "Dün"
    } else if diff < 7 {
        "Son 7 gün"
    } else if diff < 30 {
        "Son 30 gün"
    } else {
        "Daha eski"
    }
}

pub fn greeting() -> &'static str {
    use chrono::Timelike;
    let h = Local::now().hour();
    match h {
        5..=11 => "Günaydın",
        12..=17 => "İyi günler",
        18..=22 => "İyi akşamlar",
        _ => "İyi geceler",
    }
}

pub fn format_size(b: u64) -> String {
    if b < 1024 {
        format!("{b} B")
    } else if b < 1024 * 1024 {
        format!("{:.1} KB", b as f64 / 1024.0)
    } else {
        format!("{:.1} MB", b as f64 / 1024.0 / 1024.0)
    }
}

pub const UNTITLED: &str = "Yeni sohbet";

fn upper_tr(c: char) -> String {
    match c {
        'i' => "İ".into(),
        'ı' => "I".into(),
        _ => c.to_uppercase().to_string(),
    }
}

pub fn lower_tr(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'İ' => "i".to_string(),
            'I' => "ı".to_string(),
            _ => c.to_lowercase().to_string(),
        })
        .collect()
}

/// Mesajdan kısa başlık çıkarır. Yalnızca selamlaşmaysa None.
pub fn make_title(text: &str) -> Option<String> {
    let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.is_empty() {
        return None;
    }
    let low = lower_tr(&clean);
    let small = [
        "selam", "selamun aleyküm", "sa", "s.a", "merhaba", "meraba", "slm", "mrb", "hey", "hi", "hello", "naber", "nasılsın",
        "günaydın", "iyi günler", "iyi akşamlar", "iyi geceler", "kanka",
    ];
    let trimmed = low.trim_matches(|c: char| c.is_whitespace() || ",!.?".contains(c));
    if small.contains(&trimmed) {
        return None;
    }
    let words: Vec<&str> = clean.split(' ').collect();
    let mut title: String = words.iter().take(5).cloned().collect::<Vec<_>>().join(" ").chars().take(40).collect();
    title = title.trim_end_matches(|c: char| c.is_whitespace() || ",.;:!?".contains(c)).to_string();
    if words.len() > 5 {
        title.push('…');
    }
    let mut ch = title.chars();
    ch.next().map(|f| upper_tr(f) + ch.as_str())
}

pub fn est_tokens(s: &str) -> u64 {
    (s.chars().count() as u64 + 3) / 4
}
