//! OpenAI uyumlu sohbet API'si (SSE akışı), web araması, görsel üretimi ve demo modu.
//! Tüm ağ işleri ayrı iş parçacıklarında çalışır; sonuçlar kanal üzerinden arayüze gelir.
use crate::model::{resolve_data_url, Attachment, Effort, Message, Provider, Role, Source, Speed};
use crate::models::{real_model_id, thinks, ApiModel};
use crate::mock::MockReply;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;

pub const API_BASE: &str = "https://sentez-api.vercel.app/v1";
pub const NIM_BASE: &str = "https://integrate.api.nvidia.com/v1";

pub fn base(p: Provider) -> &'static str {
    match p {
        Provider::Nvidia => NIM_BASE,
        Provider::Sentez => API_BASE,
    }
}

pub enum Kind {
    Reasoning(String),
    Content(String),
    Sources(Vec<Source>),
    Searching(bool),
    Image(String),
    Done,
    Err(String),
    Models(Vec<ApiModel>),
    KeyTest(Result<(), String>),
}

pub struct Ev {
    pub conv: String,
    pub msg: String,
    pub kind: Kind,
}

/// Hata kodu → (başlık, açıklama, tekrar dene?)
pub fn error_info(code: &str) -> (&'static str, &'static str, bool) {
    match code {
        "auth" => ("API anahtarı geçersiz", "Anahtar eksik ya da hatalı. Ayarlar → API bölümünden anahtarını kontrol et.", false),
        "network" => ("Bağlantı kurulamadı", "İnternet bağlantını kontrol edip tekrar dene.", true),
        "timeout" => ("İstek zaman aşımına uğradı", "Sunucu zamanında yanıt vermedi. Biraz sonra tekrar dene.", true),
        "rate_limit" => ("Çok fazla istek", "Kısa sürede çok fazla mesaj gönderdin. Birkaç saniye bekleyip tekrar dene.", true),
        "server" => ("Sunucu hatası", "Bir şeyler ters gitti. Bu bizden kaynaklanıyor, lütfen tekrar dene.", true),
        "model_unavailable" => ("Model şu an kullanılamıyor", "Seçtiğin model geçici olarak yanıt vermiyor. Başka bir model seçmeyi dene.", true),
        "image_failed" => ("Görsel oluşturulamadı", "Görsel üretilirken bir sorun oluştu. İstemi biraz değiştirip tekrar dene.", true),
        "content_filtered" => ("İstek yanıtlanamadı", "Bu istek güvenlik kuralları nedeniyle yanıtlanamıyor. Farklı bir şekilde ifade etmeyi dene.", false),
        "context_too_long" => ("Sohbet çok uzun", "Bu sohbet modelin sınırını aştı. Yeni bir sohbet başlatmayı dene.", false),
        "file_too_large" => ("Dosya çok büyük", "Dosya boyutu en fazla 10 MB olabilir.", false),
        "file_too_many" => ("Çok fazla dosya", "Bir mesaja en fazla 5 dosya ekleyebilirsin.", false),
        "file_unsupported" => ("Dosya türü desteklenmiyor", "Bu dosya türü şu an eklenemiyor.", false),
        _ => ("Beklenmeyen bir hata oluştu", "Yanıt üretilemedi. Lütfen tekrar dene.", true),
    }
}

fn code_from_status(status: u16, body: &str) -> String {
    let b = body.to_lowercase();
    let c = if status == 401 || status == 403 {
        "auth"
    } else if status == 429 {
        "rate_limit"
    } else if status == 408 || status == 504 {
        "timeout"
    } else if status == 413 || b.contains("context") || b.contains("too long") || (b.contains("maximum") && b.contains("token")) {
        "context_too_long"
    } else if b.contains("content policy") || b.contains("content_policy") || b.contains("content filter") || b.contains("safety") {
        "content_filtered"
    } else if status == 404 || (b.contains("model") && (b.contains("not found") || b.contains("unavailable"))) {
        "model_unavailable"
    } else if status >= 500 {
        "server"
    } else {
        "unknown"
    };
    c.to_string()
}

fn code_from_err(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(s, resp) => {
            let body = resp.into_string().unwrap_or_default();
            code_from_status(s, &body)
        }
        ureq::Error::Transport(t) => {
            let s = t.to_string().to_lowercase();
            if s.contains("timed out") || s.contains("timeout") {
                "timeout".into()
            } else {
                "network".into()
            }
        }
    }
}

fn agent(read_secs: u64) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(read_secs))
        .user_agent("Sentez-egui/0.1")
        .build()
}

/* ───────────── Mesajları OpenAI biçimine çevir ───────────── */

pub struct ChatReq {
    pub key: String,
    pub provider: Provider,
    pub model: String,
    pub history: Vec<Message>,
    pub system_prompt: String,
    pub user_name: String,
    pub effort: Effort,
    pub web_query: Option<String>,
}

fn user_content(content: &str, atts: &[Attachment]) -> Value {
    if atts.is_empty() {
        return json!(content);
    }
    let images: Vec<&Attachment> = atts.iter().filter(|a| a.mime.starts_with("image/") && a.data_url.is_some()).collect();
    let others: Vec<String> = atts
        .iter()
        .filter(|a| !(a.mime.starts_with("image/") && a.data_url.is_some()))
        .map(|a| if a.text.is_some() { format!("[Ekli belge: {}]", a.name) } else { format!("[Ekli dosya: {}]", a.name) })
        .collect();
    let mut text = vec![content.to_string()];
    text.extend(others);
    let text = text.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n\n");
    if images.is_empty() {
        return json!(text);
    }
    let mut parts = vec![json!({"type":"text","text": if text.is_empty() { "Bu görseli incele.".to_string() } else { text }})];
    for a in images {
        if let Some(url) = a.data_url.as_deref().and_then(resolve_data_url) {
            parts.push(json!({"type":"image_url","image_url":{"url": url}}));
        }
    }
    json!(parts)
}

fn sources_prompt(src: &[Source]) -> String {
    if src.is_empty() {
        return "Kullanıcı web'de arama yapılmasını istedi ancak sonuç bulunamadı. Bunu belirt ve bildiklerinle yanıtla.".into();
    }
    let list = src
        .iter()
        .enumerate()
        .map(|(i, s)| format!("[{}] {} ({}): {}", i + 1, s.title, s.url, s.snippet))
        .collect::<Vec<_>>()
        .join("\n");
    format!("Aşağıda web aramasından gelen kaynaklar var. Uygun olduğunda yanıtında [1], [2] gibi atıf yap.\n\n{list}")
}

pub fn build_messages(r: &ChatReq, sources: Option<&[Source]>) -> Vec<Value> {
    let mut docs = String::new();
    let mut seen = std::collections::HashSet::new();
    for m in &r.history {
        for a in &m.attachments {
            if let Some(t) = &a.text {
                if seen.insert(a.id.clone()) {
                    let t: String = t.chars().take(30_000).collect();
                    docs.push_str(&format!("### {}\n{}\n\n", a.name, t));
                }
            }
        }
    }
    let mut sys = vec![];
    if !r.system_prompt.trim().is_empty() {
        sys.push(r.system_prompt.trim().to_string());
    }
    if !r.user_name.trim().is_empty() {
        sys.push(format!("Kullanıcının adı: {}.", r.user_name.trim()));
    }
    if !docs.is_empty() {
        sys.push(format!("Kullanıcı aşağıdaki belge(ler)i yükledi. Belgeyle ilgili soruları öncelikle bu içeriğe dayanarak yanıtla; cevap belgede yoksa bunu açıkça söyle.\n\n{docs}"));
    }
    if let Some(s) = sources {
        sys.push(sources_prompt(s));
    }
    let mut out = vec![];
    if !sys.is_empty() {
        out.push(json!({"role":"system","content": sys.join("\n\n")}));
    }
    for m in &r.history {
        if m.status == crate::model::Status::Error {
            continue;
        }
        match m.role {
            Role::User => out.push(json!({"role":"user","content": user_content(&m.content, &m.attachments)})),
            Role::Assistant => {
                if !m.content.is_empty() {
                    out.push(json!({"role":"assistant","content": m.content}));
                }
            }
        }
    }
    out
}

/* ───────────── Web araması (Vikipedi) ───────────── */

fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&quot;", "\"").replace("&amp;", "&").replace("&#039;", "'").replace("&lt;", "<").replace("&gt;", ">")
}

pub fn wiki_search(query: &str) -> Vec<Source> {
    for lang in ["tr", "en"] {
        let url = format!("https://{lang}.wikipedia.org/w/api.php");
        let res = agent(15)
            .get(&url)
            .query("action", "query")
            .query("list", "search")
            .query("srsearch", query)
            .query("format", "json")
            .query("utf8", "1")
            .query("srlimit", "5")
            .call();
        if let Ok(r) = res {
            if let Ok(v) = r.into_json::<Value>() {
                let items = v["query"]["search"].as_array().cloned().unwrap_or_default();
                let out: Vec<Source> = items
                    .iter()
                    .map(|it| {
                        let title = it["title"].as_str().unwrap_or("").to_string();
                        Source {
                            url: format!("https://{lang}.wikipedia.org/wiki/{}", title.replace(' ', "_")),
                            snippet: strip_tags(it["snippet"].as_str().unwrap_or("")),
                            title,
                        }
                    })
                    .collect();
                if !out.is_empty() {
                    return out;
                }
            }
        }
    }
    vec![]
}

/* ───────────── Sohbet akışı ───────────── */

pub fn spawn_chat(ctx: egui::Context, tx: Sender<Ev>, conv: String, msg: String, req: ChatReq, cancel: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let send = |k: Kind| {
            let _ = tx.send(Ev { conv: conv.clone(), msg: msg.clone(), kind: k });
            ctx.request_repaint();
        };
        match run_chat(&req, &cancel, &send) {
            Ok(()) => send(Kind::Done),
            Err(code) => {
                if !cancel.load(Ordering::Relaxed) {
                    send(Kind::Err(code))
                }
            }
        }
    });
}

fn run_chat(req: &ChatReq, cancel: &AtomicBool, send: &dyn Fn(Kind)) -> Result<(), String> {
    let mut sources: Option<Vec<Source>> = None;
    if let Some(q) = &req.web_query {
        send(Kind::Searching(true));
        let s = wiki_search(q);
        send(Kind::Sources(s.clone()));
        send(Kind::Searching(false));
        sources = Some(s);
    }
    if cancel.load(Ordering::Relaxed) {
        return Ok(());
    }
    let messages = build_messages(req, sources.as_deref());
    let model = real_model_id(req.provider, &req.model);
    let mut body = json!({"model": model, "messages": messages, "stream": true});
    if thinks(&req.model) && req.provider == Provider::Sentez {
        body["reasoning_effort"] = json!(req.effort.api());
    }
    let resp = agent(60)
        .post(&format!("{}/chat/completions", base(req.provider)))
        .set("Authorization", &format!("Bearer {}", req.key))
        .set("Content-Type", "application/json")
        .send_json(body)
        .map_err(code_from_err)?;

    let is_sse = resp.content_type().contains("event-stream");
    if !is_sse {
        let j: Value = resp.into_json().map_err(|_| "unknown".to_string())?;
        let m = &j["choices"][0]["message"];
        if let Some(r) = m["reasoning_content"].as_str().or(m["reasoning"].as_str()) {
            send(Kind::Reasoning(r.to_string()));
        }
        if let Some(c) = m["content"].as_str() {
            send(Kind::Content(c.to_string()));
        }
        return Ok(());
    }

    let reader = BufReader::new(resp.into_reader());
    for line in reader.lines() {
        if cancel.load(Ordering::Relaxed) {
            return Ok(());
        }
        let line = match line {
            Ok(l) => l,
            Err(e) => {
                let s = e.to_string().to_lowercase();
                return Err(if s.contains("timed out") { "timeout".into() } else { "network".into() });
            }
        };
        let line = line.trim();
        let Some(data) = line.strip_prefix("data:") else { continue };
        let data = data.trim();
        if data.is_empty() || data == "[DONE]" {
            continue;
        }
        let Ok(j) = serde_json::from_str::<Value>(data) else { continue };
        if let Some(err) = j.get("error") {
            return Err(code_from_status(500, &err["message"].as_str().unwrap_or("").to_string()));
        }
        let d = &j["choices"][0]["delta"];
        if let Some(r) = d["reasoning_content"].as_str().or(d["reasoning"].as_str()) {
            if !r.is_empty() {
                send(Kind::Reasoning(r.to_string()));
            }
        }
        if let Some(c) = d["content"].as_str() {
            if !c.is_empty() {
                send(Kind::Content(c.to_string()));
            }
        }
    }
    Ok(())
}

/* ───────────── Görsel üretimi ───────────── */

pub fn spawn_image(ctx: egui::Context, tx: Sender<Ev>, conv: String, msg: String, key: String, provider: Provider, model: String, prompt: String, cancel: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let send = |k: Kind| {
            let _ = tx.send(Ev { conv: conv.clone(), msg: msg.clone(), kind: k });
            ctx.request_repaint();
        };
        let res = agent(120)
            .post(&format!("{}/images/generations", base(provider)))
            .set("Authorization", &format!("Bearer {key}"))
            .send_json(json!({"model": real_model_id(provider, &model), "prompt": prompt, "n": 1}));
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        match res {
            Ok(r) => {
                let j: Value = r.into_json().unwrap_or(Value::Null);
                let item = &j["data"][0];
                if let Some(b) = item["b64_json"].as_str() {
                    send(Kind::Image(format!("data:image/png;base64,{b}")));
                    send(Kind::Done);
                } else if let Some(u) = item["url"].as_str() {
                    send(Kind::Image(u.to_string()));
                    send(Kind::Done);
                } else {
                    send(Kind::Err("image_failed".into()));
                }
            }
            Err(e) => {
                let c = code_from_err(e);
                send(Kind::Err(if c == "unknown" || c == "server" { "image_failed".into() } else { c }));
            }
        }
    });
}

/* ───────────── Model listesi ve anahtar testi ───────────── */

pub fn spawn_models(ctx: egui::Context, tx: Sender<Ev>, provider: Provider) {
    std::thread::spawn(move || {
        let res = agent(10).get(&format!("{}/models", base(provider))).call();
        if let Ok(r) = res {
            if let Ok(j) = r.into_json::<Value>() {
                let arr = j["data"].as_array().cloned().or_else(|| j.as_array().cloned()).unwrap_or_default();
                let list: Vec<ApiModel> = arr
                    .iter()
                    .filter_map(|m| {
                        let id = m["id"].as_str()?.to_string();
                        let image = m["type"].as_str() == Some("image") || id.starts_with("foto");
                        Some(ApiModel { id, image })
                    })
                    .collect();
                if !list.is_empty() {
                    let _ = tx.send(Ev { conv: String::new(), msg: String::new(), kind: Kind::Models(list) });
                    ctx.request_repaint();
                }
            }
        }
    });
}

pub fn spawn_key_test(ctx: egui::Context, tx: Sender<Ev>, provider: Provider, key: String, model: String) {
    std::thread::spawn(move || {
        let res = agent(20)
            .post(&format!("{}/chat/completions", base(provider)))
            .set("Authorization", &format!("Bearer {key}"))
            .send_json(json!({"model": real_model_id(provider, &model), "max_tokens": 1, "messages":[{"role":"user","content":"hi"}]}));
        let out = match res {
            Ok(_) => Ok(()),
            Err(e) => Err(code_from_err(e)),
        };
        let _ = tx.send(Ev { conv: String::new(), msg: String::new(), kind: Kind::KeyTest(out) });
        ctx.request_repaint();
    });
}

/* ───────────── Demo modu ───────────── */

pub fn spawn_demo(ctx: egui::Context, tx: Sender<Ev>, conv: String, msg: String, reply: MockReply, speed: Speed, web: bool, cancel: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let send = |k: Kind| {
            let _ = tx.send(Ev { conv: conv.clone(), msg: msg.clone(), kind: k });
            ctx.request_repaint();
        };
        let delay = match speed {
            Speed::Slow => 45,
            Speed::Normal => 18,
            Speed::Fast => 5,
        };
        let sleep = |ms: u64| std::thread::sleep(Duration::from_millis(ms));
        if web {
            send(Kind::Searching(true));
            let s = wiki_search("sentez");
            send(Kind::Sources(s));
            send(Kind::Searching(false));
        }
        sleep(450);
        let stream = |text: &str, mk: &dyn Fn(String) -> Kind| -> bool {
            let chars: Vec<char> = text.chars().collect();
            for ch in chars.chunks(3) {
                if cancel.load(Ordering::Relaxed) {
                    return false;
                }
                send(mk(ch.iter().collect()));
                sleep(delay);
            }
            true
        };
        if let Some(r) = &reply.reasoning {
            if !stream(r, &Kind::Reasoning) {
                return;
            }
            sleep(200);
        }
        if !stream(&reply.content, &Kind::Content) {
            return;
        }
        if let Some(img) = reply.image {
            send(Kind::Image(img));
        }
        send(Kind::Done);
    });
}

/// Dosya içeriğini (metin) güvenli biçimde oku.
pub fn read_limited(path: &std::path::Path, max: usize) -> Option<Vec<u8>> {
    let f = std::fs::File::open(path).ok()?;
    let mut buf = vec![];
    f.take(max as u64).read_to_end(&mut buf).ok()?;
    Some(buf)
}
