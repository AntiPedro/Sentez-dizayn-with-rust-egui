//! Demo modu: API anahtarı yokken üretilen sahte yanıtlar.
use crate::model::{Attachment, Effort};
use crate::models::{family, pretty_name, thinks};
use base64::Engine;

pub struct MockReply {
    pub reasoning: Option<String>,
    pub content: String,
    pub image: Option<String>,
}

fn hash(s: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in s.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(16777619);
    }
    h
}

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let mut t = (self.0 ^ (self.0 >> 15)).wrapping_mul(1 | self.0);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        ((t ^ (t >> 14)) as f64 / 4294967296.0) as f32
    }
}

pub fn make_image(prompt: &str) -> String {
    let mut r = Rng(hash(prompt).max(1));
    let base_hue = (r.next() * 360.0) as i32;
    let mut blobs = String::new();
    for _ in 0..7 {
        let hue = (base_hue + (r.next() * 80.0) as i32 - 40 + 360) % 360;
        let sat = 55 + (r.next() * 30.0) as i32;
        let light = 55 + (r.next() * 30.0) as i32;
        blobs += &format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"hsl({} {}% {}%)\" opacity=\"{:.2}\"/>",
            (r.next() * 1024.0) as i32,
            (r.next() * 1024.0) as i32,
            130 + (r.next() * 260.0) as i32,
            hue,
            sat,
            light,
            0.55 + r.next() * 0.4
        );
    }
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1024\" height=\"1024\" viewBox=\"0 0 1024 1024\"><defs><filter id=\"b\" x=\"-30%\" y=\"-30%\" width=\"160%\" height=\"160%\"><feGaussianBlur stdDeviation=\"60\"/></filter></defs><rect width=\"1024\" height=\"1024\" fill=\"hsl({} 30% 92%)\"/><g filter=\"url(#b)\">{}</g></svg>",
        base_hue, blobs
    );
    format!("data:image/svg+xml;base64,{}", base64::engine::general_purpose::STANDARD.encode(svg))
}

fn short(s: &str, n: usize) -> String {
    let t = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() > n {
        format!("{}…", t.chars().take(n - 1).collect::<String>())
    } else {
        t
    }
}

fn code_sample(p: &str) -> String {
    let intro = "İşte üzerinden başlayabileceğin temiz bir örnek:";
    let l = p.to_lowercase();
    if l.contains("python") || l.contains(".py") || l.contains("fibonacci") {
        format!("{intro}\n\n```python\ndef fibonacci(n: int) -> list[int]:\n    \"\"\"İlk n fibonacci sayısını döndürür.\"\"\"\n    seq = [0, 1]\n    while len(seq) < n:\n        seq.append(seq[-1] + seq[-2])\n    return seq[:n]\n\nprint(fibonacci(10))\n```\n\n**O(n)** zamanda çalışır ve okunabilir kalır.")
    } else if l.contains("react") || l.contains("jsx") || l.contains("tsx") || l.contains("bileşen") || l.contains("component") {
        format!("{intro}\n\n```tsx\nimport {{ useState }} from \"react\";\n\nexport function Counter() {{\n  const [count, setCount] = useState(0);\n\n  return (\n    <button\n      onClick={{() => setCount((c) => c + 1)}}\n      className=\"rounded-full bg-black px-5 py-2 text-white\"\n    >\n      Tıklama: {{count}}\n    </button>\n  );\n}}\n```\n\nState bileşenin içinde durur, böylece test etmesi kolay olur.")
    } else if l.contains("rust") {
        format!("{intro}\n\n```rust\nfn fibonacci(n: usize) -> Vec<u64> {{\n    let mut seq = vec![0, 1];\n    while seq.len() < n {{\n        let next = seq[seq.len() - 1] + seq[seq.len() - 2];\n        seq.push(next);\n    }}\n    seq.truncate(n);\n    seq\n}}\n\nfn main() {{\n    println!(\"{{:?}}\", fibonacci(10));\n}}\n```\n\nBellek güvenli, hızlı ve okunabilir.")
    } else if l.contains("html") || l.contains("css") {
        format!("{intro}\n\n```html\n<button class=\"pill\">Merhaba</button>\n\n<style>\n  .pill {{\n    padding: 10px 22px;\n    border: 0;\n    border-radius: 999px;\n    background: #0d0d0d;\n    color: #fff;\n    transition: transform .15s ease;\n  }}\n  .pill:hover {{ transform: translateY(-1px); }}\n</style>\n```\n\nYuvarlak köşeler ve küçük bir hover hareketi onu samimi gösterir.")
    } else {
        format!("{intro}\n\n```ts\nexport function debounce<T extends (...args: any[]) => void>(fn: T, wait = 250) {{\n  let timer: ReturnType<typeof setTimeout> | undefined;\n  return (...args: Parameters<T>) => {{\n    clearTimeout(timer);\n    timer = setTimeout(() => fn(...args), wait);\n  }};\n}}\n\nconst onSearch = debounce((q: string) => console.log(q), 300);\nonSearch(\"sentez\");\n```\n\nHer tuş vuruşunda iş tetiklememek için kullanabilirsin.")
    }
}

pub fn build_reply(prompt: &str, atts: &[Attachment], model_id: &str, is_image: bool, user_name: &str, effort: Effort) -> MockReply {
    let p = prompt.trim();
    let l = p.to_lowercase();
    let name = user_name.trim();
    let model = pretty_name(model_id);

    if is_image {
        return MockReply {
            reasoning: None,
            content: format!("**\"{}\"** isteğin için bir görsel hazırladım. Bu bir demo çıktısıdır; görsel uç noktası bağlandığında gerçek sonuçlar burada görünecek.", short(p, 60)),
            image: Some(make_image(if p.is_empty() { "sentez" } else { p })),
        };
    }

    let starts = |ws: &[&str]| ws.iter().any(|w| l.starts_with(w));
    let has = |ws: &[&str]| ws.iter().any(|w| l.contains(w));
    let (mut content, thought);
    if starts(&["selam", "merhaba", "slm", "günaydın", "iyi akşamlar", "hello", "hi ", "hey", "sa "]) || l == "sa" || l == "hi" {
        content = format!("Merhaba{}! 👋 Ben **{}**. Bugün ne üzerinde çalışıyoruz?", if name.is_empty() { String::new() } else { format!(" {name}") }, model);
        thought = "Bir selamlama. Sıcak ve kısa tutup ne istediğini sorayım.".to_string();
    } else if has(&["kimsin", "nesin", "adın ne", "who are you"]) {
        content = format!("Ben **{model}**, Sentez model ailesinin bir parçasıyım. Şu an demo modunda sahte yanıtlar veriyorum; Ayarlar → API bölümünden anahtarını eklersen gerçek yanıtlar alırsın.");
        thought = "Kimliğimi soruyor. Dürüstçe cevaplayayım: şu an demo modundayım.".into();
    } else if has(&["teşekkür", "sağ ol", "sağol", "eyvallah", "thanks"]) {
        content = "Rica ederim! Başka bir şeye ihtiyacın olursa söylemen yeterli. ✨".into();
        thought = "Bir teşekkür. Kısa ve samimi cevap vereyim.".into();
    } else if has(&["kod", "code", "fonksiyon", "function", "script", "react", "python", "javascript", "typescript", "html", "css", "bileşen", "component", "rust"]) {
        content = code_sample(p);
        thought = "Kod istiyor. Kısa, çalıştırılabilir bir örnek ve tek satırlık açıklama en iyisi.".into();
    } else if has(&["en iyi", "öner", "liste", "karşılaştır", "fark", "nedir", "best"]) {
        content = "Tek bir doğru cevap yok, ihtiyacına göre değişir. İşte kısa bir özet:\n\n### 1. Basit başla\n- **Şunun için ideal:** hızlıca çalışan bir temel kurmak.\n- **Neden:** daha az parça, sonradan değiştirmesi kolay.\n\n### 2. Önemli yerde derinleş\n- **Şunun için ideal:** kullanıcının gerçekten dokunduğu kısımlar.\n- **Neden:** cila, dikkatin en yüksek olduğu yerde işe yarar.\n\n### 3. Ölç, sonra karar ver\n- **Şunun için ideal:** tartışmaları veriyle bitirmek.\n- **Neden:** küçük denemeler uzun tartışmalardan iyidir.\n\n> Hedefin hakkında biraz daha bilgi verirsen seçenekleri daraltabilirim.".into();
        thought = "Açık uçlu bir öneri sorusu. Artı/eksileriyle yapılı bir özet sunup bağlam isteyeyim.".into();
    } else {
        content = format!("Güzel soru. Şunu sordun: *\"{}\"*\n\nBen şöyle yaklaşırdım:\n\n1. **Hedefi netleştir** — iyi bir sonuç neye benzer?\n2. **Parçala** — küçük ve kontrol edilebilir adımlara böl.\n3. **Tekrarla** — en küçük adımı dene ve ayarla.\n\nBu, **{}** modelinden gelen bir **mock yanıttır**. Sohbet uç noktası bağlandığında burada gerçek cevaplar göreceksin.", short(p, 90), model);
        thought = format!("Kullanıcı şunu yazdı: \"{}\". Özel bir niyet yok; genel, adım adım bir yaklaşım sunacağım.", short(p, 60));
    }

    if !atts.is_empty() {
        let names = atts.iter().map(|a| a.name.clone()).collect::<Vec<_>>().join(", ");
        content = format!("📎 {} dosya aldım: *{}*.\n\n{}", atts.len(), short(&names, 80), content);
    }

    let thinking = thinks(model_id) || (effort == Effort::High && family(model_id) != "snap");
    let plan = ["niyeti anla", "uygun formatı seç", "tonu samimi tut", "cevabı bir kez daha kontrol et"];
    let reasoning = if thinking {
        Some(match effort {
            Effort::Low => thought,
            Effort::Medium => format!(
                "{thought}\n\nPlan: {}.",
                plan.iter().enumerate().map(|(i, x)| format!("{}) {}", i + 1, x)).collect::<Vec<_>>().join(", ")
            ),
            Effort::High => format!(
                "{thought}\n\n{}\n\nDoğrulama: taslağı yeniden okuyorum, uç durumları kontrol ediyorum, ifadeyi sadeleştiriyorum.",
                plan.iter().enumerate().map(|(i, x)| format!("{}. {}", i + 1, x)).collect::<Vec<_>>().join("\n")
            ),
        })
    } else {
        None
    };
    MockReply { reasoning, content, image: None }
}
