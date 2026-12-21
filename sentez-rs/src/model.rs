//! Veri tipleri, kalıcılık (JSON dosyaları) ve küçük yardımcılar.
use chrono::{Datelike, Local, TimeZone};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Sender};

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

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub created_at: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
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

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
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
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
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

#[cfg(test)]
thread_local! {
    static TEST_DIR: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// Testlerde bu iş parçacığı için yalıtılmış geçici bir veri klasörü kullanır.
#[cfg(test)]
pub fn use_temp_data_dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("sentez-test-{}", uid()));
    std::fs::create_dir_all(&d).unwrap();
    TEST_DIR.with(|t| *t.borrow_mut() = Some(d.clone()));
    d
}

pub fn data_dir() -> PathBuf {
    #[cfg(test)]
    if let Some(d) = TEST_DIR.with(|t| t.borrow().clone()) {
        return d;
    }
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

/// Dosyayı önce geçici adla yazıp yeniden adlandırır (yarım dosya kalmaz).
pub fn write_atomic(path: &std::path::Path, data: &[u8]) {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    if std::fs::write(&tmp, data).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

/* ───────────── arka plan yazıcısı ───────────── */

enum Job {
    Write(PathBuf, String),
    Remove(PathBuf),
    Flush(Sender<()>),
}

/// Disk yazımlarını arayüz iş parçacığının dışında yapar. İşler sırayla işlenir.
pub struct Saver {
    tx: Sender<Job>,
}

impl Saver {
    pub fn new() -> Self {
        let (tx, rx) = channel::<Job>();
        std::thread::Builder::new()
            .name("sentez-saver".into())
            .spawn(move || {
                while let Ok(job) = rx.recv() {
                    match job {
                        Job::Write(p, s) => write_atomic(&p, s.as_bytes()),
                        Job::Remove(p) => {
                            let _ = std::fs::remove_file(p);
                        }
                        Job::Flush(ack) => {
                            let _ = ack.send(());
                        }
                    }
                }
            })
            .ok();
        Saver { tx }
    }

    /// Serileştirme çağıran tarafta yapılır, yalnızca disk G/Ç arka planda kalır.
    pub fn save<T: Serialize>(&self, path: PathBuf, v: &T) {
        if let Ok(s) = serde_json::to_string(v) {
            let _ = self.tx.send(Job::Write(path, s));
        }
    }

    pub fn remove(&self, path: PathBuf) {
        let _ = self.tx.send(Job::Remove(path));
    }

    /// Bekleyen tüm yazımlar bitene kadar bekler (uygulama kapanırken).
    pub fn flush(&self) {
        let (a, b) = channel();
        if self.tx.send(Job::Flush(a)).is_ok() {
            let _ = b.recv_timeout(std::time::Duration::from_secs(10));
        }
    }
}

impl Default for Saver {
    fn default() -> Self {
        Self::new()
    }
}

/* ───────────── sohbet dosyaları (her sohbet ayrı) ───────────── */

pub fn chats_dir() -> PathBuf {
    let d = data_dir().join("chats");
    let _ = std::fs::create_dir_all(&d);
    d
}

fn safe_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

pub fn conv_path(id: &str) -> PathBuf {
    chats_dir().join(format!("{id}.json"))
}

/// Tüm sohbetleri okur. Eski tek dosyalı `chats.json` varsa yeni düzene taşır.
pub fn load_chats() -> Vec<Conversation> {
    let mut out: Vec<Conversation> = vec![];
    if let Ok(rd) = std::fs::read_dir(chats_dir()) {
        for e in rd.flatten() {
            let path = e.path();
            if path.extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            if let Some(mut c) = std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str::<Conversation>(&s).ok()) {
                if safe_id(&c.id) {
                    if externalize_conv(&mut c) {
                        write_atomic(&conv_path(&c.id), serde_json::to_string(&c).unwrap_or_default().as_bytes());
                    }
                    out.push(c);
                }
            }
        }
    }
    let legacy = data_dir().join("chats.json");
    if out.is_empty() && legacy.exists() {
        if let Some(mut list) = std::fs::read_to_string(&legacy).ok().and_then(|s| serde_json::from_str::<Vec<Conversation>>(&s).ok()) {
            for c in &mut list {
                if !safe_id(&c.id) {
                    c.id = uid();
                }
                externalize_conv(c);
                write_atomic(&conv_path(&c.id), serde_json::to_string(c).unwrap_or_default().as_bytes());
            }
            let _ = std::fs::rename(&legacy, data_dir().join("chats.json.bak"));
            out = list;
        }
    }
    out.sort_by_key(|c| c.created_at);
    out
}

/* ───────────── blob deposu: görseller diskte, bellekte yalnızca referans ───────────── */

pub const BLOB: &str = "blob:";

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn blobs_dir() -> PathBuf {
    let d = data_dir().join("blobs");
    let _ = std::fs::create_dir_all(&d);
    d
}

fn thumbs_dir() -> PathBuf {
    let d = data_dir().join("thumbs");
    let _ = std::fs::create_dir_all(&d);
    d
}

fn mime_ext(mime: &str) -> &'static str {
    match mime {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/svg+xml" => "svg",
        _ => "bin",
    }
}

fn ext_mime(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "jpg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

/// `blob:` referansındaki dosya adı (yol kaçışı denemelerini reddeder).
pub fn blob_name(r: &str) -> Option<&str> {
    let n = r.strip_prefix(BLOB)?;
    if n.is_empty() || n.contains('/') || n.contains('\\') || n.contains("..") {
        None
    } else {
        Some(n)
    }
}

/// Baytları içeriğe göre adlandırılmış dosyaya yazar, `blob:<ad>` referansı döndürür.
pub fn blob_put(bytes: &[u8], mime: &str) -> Option<String> {
    let name = format!("{:016x}{:x}.{}", fnv1a(bytes), bytes.len(), mime_ext(mime));
    let path = blobs_dir().join(&name);
    if !path.exists() {
        write_atomic(&path, bytes);
        if !path.exists() {
            return None;
        }
    }
    Some(format!("{BLOB}{name}"))
}

pub fn blob_read(r: &str) -> Option<Vec<u8>> {
    std::fs::read(blobs_dir().join(blob_name(r)?)).ok()
}

/// `data:<mime>;base64,<...>` adresini diske alır; başka biçimlerde None döner.
pub fn externalize_data_url(s: &str) -> Option<String> {
    use base64::Engine;
    let rest = s.strip_prefix("data:")?;
    let (meta, b64) = rest.split_once(',')?;
    let mime = meta.strip_suffix(";base64")?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64.trim()).ok()?;
    blob_put(&bytes, mime)
}

/// API'ye gönderirken: `blob:` referansını data URL'ye çevirir, diğerlerini aynen bırakır.
pub fn resolve_data_url(r: &str) -> Option<String> {
    use base64::Engine;
    if let Some(name) = blob_name(r) {
        let bytes = blob_read(r)?;
        let mime = ext_mime(name.rsplit('.').next().unwrap_or(""));
        return Some(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)));
    }
    Some(r.to_string())
}

/// Ekranda göstermek için küçültülmüş bayt verisi (küçük görsellerde ve SVG'de orijinal).
/// Küçük sürümler diskte `thumbs/` altında önbelleğe alınır; böylece büyük fotoğraflar RAM'e tam çözünürlükte açılmaz.
pub fn blob_display(r: &str, max: u32) -> Option<Vec<u8>> {
    let name = blob_name(r)?;
    if name.ends_with(".svg") {
        return blob_read(r);
    }
    let tp = thumbs_dir().join(format!("{name}.{max}.png"));
    if let Ok(b) = std::fs::read(&tp) {
        return Some(b);
    }
    let orig = blob_read(r)?;
    let img = match image::load_from_memory(&orig) {
        Ok(i) => i,
        Err(_) => return Some(orig),
    };
    if img.width() <= max && img.height() <= max {
        return Some(orig);
    }
    let th = img.thumbnail(max, max);
    let mut buf = std::io::Cursor::new(Vec::new());
    if th.write_to(&mut buf, image::ImageFormat::Png).is_err() {
        return Some(orig);
    }
    let bytes = buf.into_inner();
    write_atomic(&tp, &bytes);
    Some(bytes)
}

fn externalize_msg(m: &mut Message) -> bool {
    let mut changed = false;
    if let Some(i) = &mut m.image {
        if i.starts_with("data:") {
            if let Some(r) = externalize_data_url(i) {
                *i = r;
                changed = true;
            }
        }
    }
    for a in &mut m.attachments {
        if let Some(d) = &mut a.data_url {
            if d.starts_with("data:") {
                if let Some(r) = externalize_data_url(d) {
                    *d = r;
                    changed = true;
                }
            }
        }
    }
    changed
}

/// Sohbetteki (dallar dahil) tüm data URL'leri diske taşır.
pub fn externalize_conv(c: &mut Conversation) -> bool {
    let mut changed = false;
    for m in &mut c.messages {
        changed |= externalize_msg(m);
    }
    for f in c.forks.values_mut() {
        for v in &mut f.variants {
            for m in v {
                changed |= externalize_msg(m);
            }
        }
    }
    changed
}

fn collect_refs(m: &Message, out: &mut std::collections::HashSet<String>) {
    if let Some(n) = m.image.as_deref().and_then(blob_name) {
        out.insert(n.to_string());
    }
    for a in &m.attachments {
        if let Some(n) = a.data_url.as_deref().and_then(blob_name) {
            out.insert(n.to_string());
        }
    }
}

/// Hiçbir sohbetin kullanmadığı blob ve küçük resim dosyalarını arka planda siler.
pub fn gc_blobs(convs: &[Conversation]) {
    let mut refs = std::collections::HashSet::new();
    for c in convs {
        c.messages.iter().for_each(|m| collect_refs(m, &mut refs));
        for f in c.forks.values() {
            f.variants.iter().flatten().for_each(|m| collect_refs(m, &mut refs));
        }
    }
    std::thread::spawn(move || {
        if let Ok(rd) = std::fs::read_dir(blobs_dir()) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if !n.ends_with(".tmp") && !refs.contains(&n) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
        if let Ok(rd) = std::fs::read_dir(thumbs_dir()) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                let base = n.rsplitn(3, '.').nth(2).unwrap_or("").to_string();
                if !refs.contains(&base) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
    });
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

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;

    fn png_bytes(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(w, h, image::Rgba([200, 30, 30, 255]));
        let mut buf = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img).write_to(&mut buf, image::ImageFormat::Png).unwrap();
        buf.into_inner()
    }

    #[test]
    fn blob_roundtrip_and_dedup() {
        use_temp_data_dir();
        let b = png_bytes(8, 8);
        let r1 = blob_put(&b, "image/png").unwrap();
        let r2 = blob_put(&b, "image/png").unwrap();
        assert_eq!(r1, r2, "aynı içerik tek dosya olmalı");
        assert!(r1.starts_with(BLOB) && r1.ends_with(".png"));
        assert_eq!(blob_read(&r1).unwrap(), b);
        assert!(resolve_data_url(&r1).unwrap().starts_with("data:image/png;base64,"));
    }

    #[test]
    fn blob_name_rejects_path_escape() {
        assert!(blob_name("blob:../../etc/passwd").is_none());
        assert!(blob_name("blob:a/b.png").is_none());
        assert!(blob_name("blob:ok.png").is_some());
        assert!(blob_name("https://x/y.png").is_none());
    }

    #[test]
    fn data_url_is_externalized() {
        use_temp_data_dir();
        let b = png_bytes(4, 4);
        let url = format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(&b));
        let r = externalize_data_url(&url).unwrap();
        assert_eq!(blob_read(&r).unwrap(), b);
        assert!(externalize_data_url("https://example.com/a.png").is_none());
    }

    #[test]
    fn display_thumbnail_is_smaller_than_original() {
        use_temp_data_dir();
        let b = png_bytes(1200, 900);
        let r = blob_put(&b, "image/png").unwrap();
        let t = blob_display(&r, 128).unwrap();
        let img = image::load_from_memory(&t).unwrap();
        assert!(img.width() <= 128 && img.height() <= 128);
        // küçük görsel olduğu gibi döner
        let small = blob_put(&png_bytes(10, 10), "image/png").unwrap();
        assert_eq!(blob_display(&small, 128).unwrap(), blob_read(&small).unwrap());
    }

    #[test]
    fn chats_are_saved_per_file_and_legacy_is_migrated() {
        let dir = use_temp_data_dir();
        let b = png_bytes(4, 4);
        let url = format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(&b));
        let mut m = Message::new(Role::User, "selam".into());
        m.attachments.push(Attachment { id: "a1".into(), name: "x.png".into(), mime: "image/png".into(), size: 1, data_url: Some(url), ..Default::default() });
        let conv = Conversation { id: "abc123".into(), title: "Eski".into(), messages: vec![m], created_at: 1, updated_at: 1, ..Default::default() };
        std::fs::write(dir.join("chats.json"), serde_json::to_string(&vec![conv]).unwrap()).unwrap();

        let loaded = load_chats();
        assert_eq!(loaded.len(), 1);
        let a = &loaded[0].messages[0].attachments[0];
        assert!(a.data_url.as_deref().unwrap().starts_with(BLOB), "data URL diske taşınmalı");
        assert!(conv_path("abc123").exists());
        assert!(dir.join("chats.json.bak").exists() && !dir.join("chats.json").exists());
        let raw = std::fs::read_to_string(conv_path("abc123")).unwrap();
        assert!(!raw.contains("base64"), "sohbet dosyasında base64 kalmamalı");

        // ikinci yükleme yeni düzenden gelir
        assert_eq!(load_chats().len(), 1);
    }

    #[test]
    fn saver_writes_in_background_and_flushes() {
        let dir = use_temp_data_dir();
        let s = Saver::new();
        let p = dir.join("x.json");
        s.save(p.clone(), &vec![1, 2, 3]);
        s.flush();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "[1,2,3]");
        s.remove(p.clone());
        s.flush();
        assert!(!p.exists());
    }

    #[test]
    fn titles() {
        assert_eq!(make_title("selam"), None);
        assert_eq!(make_title("Python ile fibonacci yaz").as_deref(), Some("Python ile fibonacci yaz"));
        assert!(make_title("bir iki üç dört beş altı yedi").unwrap().ends_with('…'));
    }
}
