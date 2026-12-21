# Sentez — Sistem Tasarımı (Rust + egui)

> Bu doküman `sentez-rs/` kod tabanının mimarisini anlatır. Diyagramlar [Mermaid](https://mermaid.js.org/) ile yazılmıştır; GitHub üzerinde doğrudan görüntülenir.

## İçindekiler

1. [Amaç ve kapsam](#1-amaç-ve-kapsam)
2. [Gereksinimler](#2-gereksinimler)
3. [Üst düzey mimari](#3-üst-düzey-mimari)
4. [Modül haritası](#4-modül-haritası)
5. [İş parçacığı ve eşzamanlılık modeli](#5-iş-parçacığı-ve-eşzamanlılık-modeli)
6. [Kare (frame) döngüsü](#6-kare-frame-döngüsü)
7. [Sohbet akışı (SSE)](#7-sohbet-akışı-sse)
8. [Veri modeli](#8-veri-modeli)
9. [Kalıcılık katmanı](#9-kalıcılık-katmanı)
10. [Sağlayıcılar ve model eşlemesi](#10-sağlayıcılar-ve-model-eşlemesi)
11. [Hata yönetimi](#11-hata-yönetimi)
12. [Performans tasarımı](#12-performans-tasarımı)
13. [Güvenlik ve gizlilik](#13-güvenlik-ve-gizlilik)
14. [Kod çalıştırma sandbox'ı](#14-kod-çalıştırma-sandboxı)
15. [Test stratejisi ve CI/CD](#15-test-stratejisi-ve-cicd)
16. [Tasarım kararları ve ödünleşimler](#16-tasarım-kararları-ve-ödünleşimler)
17. [Bilinen sınırlar ve yol haritası](#17-bilinen-sınırlar-ve-yol-haritası)

---

## 1. Amaç ve kapsam

Sentez, yapay zekâ sohbet arayüzünün **saf Rust** masaüstü sürümüdür. HTML, WebView ya da tarayıcı motoru kullanılmaz; arayüzün her pikseli `egui` (`eframe` + OpenGL/glow) ile çizilir. Çıktı tek bir yerel çalıştırılabilir dosyadır (Windows / macOS / Linux).

**Kapsam içi:** çoklu sohbet, akışlı yanıt, muhakeme (reasoning) gösterimi, Markdown, kod paneli, dosya/görsel ekleme, web araması, görsel üretimi, yerel kod çalıştırma, kullanım istatistikleri, dışa aktarma.

**Kapsam dışı:** HTML/SVG canlı önizleme, WebAssembly sandbox, paylaşım bağlantıları, sesli giriş/çıkış, PDF/DOCX metin çıkarma, ajan araçları.

## 2. Gereksinimler

### İşlevsel

| # | Gereksinim |
| --- | --- |
| F1 | Birden çok sohbet; yeniden adlandırma, silme, sabitleme, klasörler, tarihe göre gruplama |
| F2 | OpenAI uyumlu uçlardan **SSE** ile akışlı yanıt; muhakeme akışı ayrı gösterilir |
| F3 | İki sağlayıcı: **NVIDIA NIM** ve **Sentez API**; API anahtarı yoksa **demo mod** |
| F4 | Yanıt dalları (`‹ 1/2 ›`), düzenleyip yeniden gönderme, yeniden üretme, durdurma |
| F5 | Markdown + sözdizimi renklendirme; kod bloklarını dosya kartı ve yan panelde gösterme |
| F6 | Dosya/fotoğraf ekleme (diyalog + sürükle-bırak), metin dosyalarından soru sorma |
| F7 | Web araması (Vikipedi), görsel üretimi, kullanım sayacı ve 14 günlük grafik |
| F8 | `Ctrl/Cmd+K` ile sohbet ve mesaj içinde arama |

### İşlevsel olmayan

| # | Gereksinim | Hedef |
| --- | --- | --- |
| N1 | Boştayken CPU | ~%0 (olay gelene kadar uyku) |
| N2 | Arayüz akıcılığı | Ağ ve disk G/Ç'si arayüz iş parçacığını asla bloklamaz |
| N3 | Bellek | Uzun sohbetlerde ve çok görselde sınırlı RAM |
| N4 | Dayanıklılık | Çökme/elektrik kesintisinde bozuk dosya yok (atomik yazım) |
| N5 | Taşınabilirlik | Tek ikili dosya, ek geliştirme paketi gerektirmez |
| N6 | Gizlilik | Veriler yalnızca yerel diskte; anahtarlar yalnızca yerel dosyada |

## 3. Üst düzey mimari

Uygulama tek süreçli, **tek arayüz iş parçacığı + kısa ömürlü işçi iş parçacıkları** modelindedir. Arayüz **anlık mod (immediate mode)** çalışır: her karede durum okunur ve çizilir. İşçiler sonuçlarını `mpsc` kanalıyla gönderir ve `ctx.request_repaint()` ile arayüzü uyandırır.

```mermaid
flowchart LR
    subgraph Desktop["Masaüstü süreci (sentez)"]
        direction TB
        subgraph UI["Arayüz iş parçacığı (eframe::App::update)"]
            APP["App<br/>durum + sohbet mantığı"]
            VIEWS["view_sidebar · view_chat · view_panel<br/>view_overlays"]
            MD["MdCache<br/>markdown ayrıştırma önbelleği"]
            APP --> VIEWS
            VIEWS --> MD
        end

        subgraph Workers["İşçi iş parçacıkları"]
            CHAT["spawn_chat<br/>SSE okuyucu"]
            IMG["spawn_image"]
            MODELS["spawn_models / spawn_key_test"]
            DEMO["spawn_demo (mock)"]
            RUN["Kod çalıştırıcı<br/>python3 / node / bash"]
            SAVER["sentez-saver<br/>disk yazıcı"]
            GC["gc_blobs"]
        end

        APP -- "ChatReq + iptal bayrağı" --> CHAT
        APP --> IMG
        APP --> MODELS
        APP --> DEMO
        CHAT -- "mpsc::Sender&lt;Ev&gt;" --> APP
        IMG -- "Ev" --> APP
        MODELS -- "Ev" --> APP
        DEMO -- "Ev" --> APP
        RUN -- "stdout/stderr (kanal)" --> APP
        APP -- "Job::Write / Remove / Flush" --> SAVER
    end

    CHAT -- "HTTPS POST /chat/completions" --> NIM[("NVIDIA NIM<br/>integrate.api.nvidia.com/v1")]
    CHAT --> SAPI[("Sentez API<br/>sentez-api.vercel.app/v1")]
    CHAT -- "web_query" --> WIKI[("Vikipedi API")]
    IMG --> SAPI
    SAVER --> DISK[("Kullanıcı veri klasörü<br/>Sentez/")]
    GC --> DISK
    APP -. "okuma (açılış)" .-> DISK
```

## 4. Modül haritası

```mermaid
flowchart TB
    main["main.rs<br/>pencere + kare döngüsü"] --> app["app.rs<br/>App durumu, sohbet mantığı,<br/>dallar, kayıt zamanlaması"]
    app --> model["model.rs<br/>veri tipleri, sohbet dosyaları,<br/>blob deposu, Saver"]
    app --> api["api.rs<br/>SSE, web araması, görsel,<br/>model listesi"]
    app --> mock["mock.rs<br/>demo yanıtları"]
    api --> models["models.rs<br/>model listesi + NIM eşlemesi"]
    api --> model

    main --> vsb["view_sidebar.rs"]
    main --> vchat["view_chat/<br/>mod · messages · composer"]
    main --> vpanel["view_panel.rs<br/>kod paneli + Çalıştır"]
    main --> vover["view_overlays.rs<br/>ayarlar + arama"]

    vchat --> md["markdown.rs<br/>pulldown-cmark → egui + MdCache"]
    vchat --> cb["codeblocks.rs<br/>kod/dosya adı ayıklama"]
    vpanel --> hl["highlight.rs<br/>sözdizimi renklendirici"]
    vpanel --> cb

    vsb --> ui["ui.rs · theme.rs · icon_data.rs<br/>elle çizilen bileşenler, renkler, SVG ikonlar"]
    vchat --> ui
    vpanel --> ui
    vover --> ui
```

| Katman | Modüller | Sorumluluk |
| --- | --- | --- |
| Sunum | `view_*`, `ui`, `theme`, `icon_data` | Çizim ve girdi; iş mantığı yok |
| Uygulama | `app`, `main` | Durum, olay işleme, sohbet yaşam döngüsü |
| Alan (domain) | `model`, `models`, `codeblocks`, `markdown`, `highlight` | Veri tipleri, ayrıştırma, renklendirme |
| Altyapı | `api`, `mock`, `Saver`, blob deposu | Ağ, disk, süreç çalıştırma |

## 5. İş parçacığı ve eşzamanlılık modeli

Paylaşımlı değiştirilebilir durum **yoktur**. İş parçacıkları arasında yalnızca iki mekanizma kullanılır:

- **Mesaj geçirme:** `std::sync::mpsc` kanalları (`Ev`, disk işleri, dosya seçici, kod çıktısı).
- **İptal bayrağı:** Akış başına `Arc<AtomicBool>`; kullanıcı "Durdur"a bastığında arayüz `true` yazar, işçi her satırda kontrol eder.

| İş parçacığı | Ömrü | Ne yapar |
| --- | --- | --- |
| Arayüz | Uygulama boyunca | Çizim, girdi, `try_recv` ile olayları durumda birleştirme |
| `spawn_chat` | Bir istek | Web araması → istek → SSE satırlarını `Ev` olarak gönderme |
| `spawn_image` | Bir istek | Görsel üretimi, sonucu `Kind::Image` ile gönderme |
| `spawn_models`, `spawn_key_test` | Bir istek | Model listesi ve anahtar doğrulama |
| `spawn_demo` | Bir yanıt | Anahtarsız modda sahte akış |
| Kod çalıştırıcı | Bir çalıştırma | Alt süreç + stdout/stderr okuma, 30 sn zaman aşımı |
| `sentez-saver` | Uygulama boyunca | Sıralı disk yazımı/silme/flush |
| `gc_blobs` | Açılışta bir kez | Kullanılmayan görselleri temizleme |

## 6. Kare (frame) döngüsü

`App::frame` her karede şu sırayı izler:

```mermaid
flowchart TD
    A([Kare başlar]) --> B["Tema ve yazı boyutu değiştiyse uygula"]
    B --> C{"forget_images?"}
    C -- evet --> C1["egui'deki görsel kopyalarını bırak<br/>MdCache.clear()"]
    C -- hayır --> D
    C1 --> D["handle_events: kanaldaki Ev'leri<br/>try_recv ile boşalt"]
    D --> E["Sürükle-bırak dosyaları ekle"]
    E --> F["Kısayollar (Ctrl/Cmd+K)"]
    F --> G{"Başlık değişti mi?"}
    G -- evet --> G1["ViewportCommand::Title gönder"]
    G -- hayır --> H
    G1 --> H["draw_sidebar → draw_code_panel →<br/>draw_main → draw_settings → draw_search"]
    H --> I["persist(now): en fazla 1,5 sn'de bir"]
    I --> J["MdCache.sweep(): kullanılmayanları at"]
    J --> K{"Kaydedilmemiş değişiklik<br/>ya da bildirim var mı?"}
    K -- evet --> K1["request_repaint_after(250–1600 ms)"]
    K -- hayır --> L([Olay gelene kadar uyku])
    K1 --> L
```

> **Önemli ayrıntı:** `ViewportCommand::Title` her çağrıda yeniden çizim ister. Bu yüzden başlık yalnızca değiştiğinde gönderilir; aksi hâlde uygulama boştayken bile sürekli çizerdi.

## 7. Sohbet akışı (SSE)

```mermaid
sequenceDiagram
    autonumber
    actor U as Kullanıcı
    participant UI as Arayüz (App)
    participant W as spawn_chat iş parçacığı
    participant S as Sağlayıcı (NIM / Sentez)
    participant K as Saver

    U->>UI: Mesajı yaz + Enter
    UI->>UI: Kullanıcı mesajı + boş asistan mesajı (Status::Streaming)
    UI->>W: ChatReq + tx + iptal bayrağı (Arc‹AtomicBool›)
    opt Web araması açık
        W->>W: wiki_search(query)
        W-->>UI: Kind::Searching(true) / Sources / Searching(false)
    end
    W->>S: POST /chat/completions {stream:true}
    S-->>W: data: {delta.reasoning_content}
    W-->>UI: Kind::Reasoning(parça) + request_repaint
    S-->>W: data: {delta.content}
    W-->>UI: Kind::Content(parça) + request_repaint
    UI->>UI: handle_events → mesaja ekle → yeniden çiz
    UI->>K: dirty_ids (≤1,5 sn'de bir)
    alt Normal bitiş
        S-->>W: data: [DONE]
        W-->>UI: Kind::Done
        UI->>UI: Status::Done, kullanım sayacı (est_tokens)
    else Kullanıcı durdurdu
        U->>UI: Durdur
        UI->>W: cancel.store(true)
        W-->>W: Sonraki satırda döngüden çık (hata gönderme)
    else Hata
        W-->>UI: Kind::Err(kod)
        UI->>UI: Status::Error + error_info(kod)
    end
```

### Olay tipleri (`api::Kind`)

| Olay | Anlamı |
| --- | --- |
| `Reasoning(String)` | Muhakeme parçası (`reasoning_content` / `reasoning`) |
| `Content(String)` | Yanıt parçası |
| `Sources(Vec<Source>)` / `Searching(bool)` | Web araması durumu ve kaynaklar |
| `Image(String)` | Üretilen görsel (data URL → diske alınır) |
| `Done` / `Err(String)` | Bitiş / hata kodu |
| `Models(Vec<ApiModel>)` / `KeyTest(Result)` | Model listesi / anahtar testi |

SSE olmayan (`content-type` ≠ `event-stream`) yanıtlar da desteklenir; JSON tek seferde okunur ve aynı olaylara dönüştürülür.

## 8. Veri modeli

```mermaid
erDiagram
    SETTINGS ||--|| APP : "ayarlar"
    META ||--|| APP : "arayüz tercihleri + kullanım"
    APP ||--o{ CONVERSATION : "sahip"
    FOLDER ||--o{ CONVERSATION : "içerir"
    CONVERSATION ||--o{ MESSAGE : "içerir"
    CONVERSATION ||--o{ FORK : "dallar"
    MESSAGE ||--o{ ATTACHMENT : "ekler"
    MESSAGE ||--o{ SOURCE : "web kaynakları"
    META ||--o{ USAGE_DAY : "14 günlük sayaç"
    ATTACHMENT }o--o| BLOB : "blob: referansı"
    MESSAGE }o--o| BLOB : "üretilen görsel"

    CONVERSATION {
        string id
        string title
        bool pinned
        string folder_id
        i64 created_at
        i64 updated_at
    }
    MESSAGE {
        string id
        Role role
        string content
        string reasoning
        string image
        string model
        Status status
        string error
        bool searching
        i64 created_at
    }
    FORK {
        string key "dallanma noktası (mesaj kimliği)"
        list variants "Vec‹Vec‹Message››"
        usize current
    }
    ATTACHMENT {
        string id
        string name
        string mime
        u64 size
        string data_url
        string text
        bool truncated
    }
    SOURCE {
        string title
        string url
        string snippet
    }
    FOLDER {
        string id
        string name
        i64 created_at
    }
    USAGE_DAY {
        string day_key "yyyy-mm-dd"
        u32 msgs
        u64 tokens_in
        u64 tokens_out
        u32 images
    }
    SETTINGS {
        ThemeMode theme
        string user_name
        Speed speed
        bool reasoning_open
        Provider api_provider
        string nim_key
        string api_key
        string system_prompt
        FontSize font_size
        bool enter_to_send
    }
    META {
        string model
        Effort effort
        bool web_search
        bool sidebar_open
        bool panel_on
        f32 panel_width
    }
```

- `Role`: `User` / `Assistant` · `Status`: `Done` / `Streaming` / `Stopped` / `Error`
- `Fork`, `Conversation.forks: HashMap<String, Fork>` içinde tutulur; her dal kendi mesaj dizisidir, `current` seçili olanı gösterir.
- `Effort` (çaba kadranı) yalnızca muhakeme yapan modellerde ve Sentez sağlayıcısında `reasoning_effort` olarak gönderilir.
- Varsayılanlar: sağlayıcı `Nvidia`, tema `Light`, model `sentez-flow-1`, Enter ile gönder açık.
- Eski dosyalarla uyum için alanların çoğu `#[serde(default)]` ile işaretlidir; yeni alan eklemek eski kayıtları bozmaz.
- Sohbetler yalnızca **sona eklenerek** büyür; bu varsayım önbellek anahtarlarını basit tutar.

## 9. Kalıcılık katmanı

```
Sentez/
  settings.json, meta.json   ayarlar ve arayüz tercihleri
  chats/<id>.json            her sohbet ayrı dosya
  blobs/                     eklenen / üretilen görseller (içeriğe göre adlandırılır)
  thumbs/                    küçültülmüş görseller (silinse yeniden üretilir)
```

```mermaid
flowchart LR
    subgraph UI["Arayüz iş parçacığı"]
        EDIT["Değişiklik<br/>dirty_ids.insert(id)"] --> TICK{"persist():<br/>son kayıttan ≥1,5 sn?"}
        TICK -- hayır --> WAIT["request_repaint_after(1,6 sn)"]
        TICK -- evet --> SER["serde_json::to_string<br/>(yalnızca değişenler)"]
        CMP["settings / meta ≠ kaydedilen?<br/>(PartialEq)"] --> SER
    end
    SER -- "Job::Write(path, json)" --> Q[("mpsc kuyruğu")]
    Q --> T["sentez-saver"]
    T --> ATOM["write_atomic:<br/>geçici dosya → rename"]
    ATOM --> FS[("Disk")]
    EXIT["on_exit"] -- "persist(force) + Job::Flush" --> Q
    T -- "Flush ack (≤10 sn)" --> EXIT
```

**Karar noktaları**

- **Sohbet başına dosya:** Tek dosyalı `chats.json` her değişiklikte tamamı yeniden yazılırdı. Artık yalnızca değişen sohbet yazılır.
- **Atomik yazım:** Geçici dosyaya yaz → yeniden adlandır; yarım yazılmış dosya oluşmaz.
- **Serileştirme çağıran tarafta, G/Ç arka planda:** Kilit/paylaşım gerekmez, kuyruk sırayı korur.
- **Göç (migration):** Eski `chats.json` ilk açılışta bölünür ve `chats.json.bak` olarak bırakılır.
- **Blob deposu:** Görseller içerik adresli (hash ile adlandırılmış) dosyalardır; sohbet JSON'unda yalnızca `blob:<ad>` referansı bulunur. Açılışta `gc_blobs` hiçbir sohbetin kullanmadığı dosyaları siler.

## 10. Sağlayıcılar ve model eşlemesi

```mermaid
flowchart LR
    SEL["Model seçici<br/>(Snap / Flow / Wave / Foto)"] --> REAL["models::real_model_id(provider, id)"]
    REAL -->|Provider::Sentez| SB["sentez-api.vercel.app/v1<br/>model = sentez-*"]
    REAL -->|Provider::Nvidia| NB["integrate.api.nvidia.com/v1<br/>model = eşlenen NIM kimliği"]
    EFF["Çaba kadranı"] -->|"thinks(model) && Sentez"| RE["body.reasoning_effort"]
    KEY["Settings::key()<br/>ayar → ortam değişkeni<br/>NIM_API_KEY / SENTEZ_API_KEY"] --> AUTH["Authorization: Bearer"]
    NOKEY{"Anahtar var mı?"} -- hayır --> DEMO["spawn_demo<br/>mock yanıtları"]
    NOKEY -- evet --> REAL
```

- **Aileler (`models::family`):** `snap`, `flow`, `wave`, `foto` (görsel modeller). `thinks()` yalnızca `wave` ailesi ve `sentez-flow-3` için doğrudur; çaba kadranı yalnızca bunlarda etkilidir.
- **NIM eşlemesi:** `real_model_id`, Sentez model adlarını (ör. `sentez-snap-1`) NVIDIA NIM model kimliklerine çevirir; Sentez sağlayıcısında kimlik olduğu gibi gider.
- **Yedek liste:** `fallback_models()` ağ yokken/yüklenemezken arayüzün boş kalmasını önler; `spawn_models` başarılı olursa liste güncellenir.
- **Soyutlama:** Her iki sağlayıcı da OpenAI uyumludur; fark yalnızca taban URL, model kimliği ve `reasoning_effort` alanıdır.

## 11. Hata yönetimi

Ağ ve HTTP hataları **kısa kodlara** indirgenir (`code_from_status`, `code_from_err`), arayüz kodu `error_info(kod)` ile `(başlık, açıklama, tekrar denenebilir mi)` üçlüsüne çevirir.

```mermaid
flowchart LR
    E1["HTTP 401/403"] --> auth
    E2["HTTP 429"] --> rate_limit
    E3["HTTP 408/504 · 'timed out'"] --> timeout
    E4["HTTP 413 · gövdede 'context' / 'too long'"] --> context_too_long
    E5["Gövdede 'content policy' / 'safety'"] --> content_filtered
    E6["HTTP 404 · 'model not found'"] --> model_unavailable
    E7["HTTP ≥500"] --> server
    E8["Taşıma (transport) hatası"] --> network
    auth & rate_limit & server & network & timeout & content_filtered & context_too_long & model_unavailable --> INFO["error_info(kod)"]
    INFO --> UIERR["Mesaj kartında hata + (varsa) 'Tekrar dene'"]
```

| Kod | Tekrar dene | Not |
| --- | --- | --- |
| `auth` | ✗ | Ayarlar → API'den anahtarı düzeltin |
| `network`, `timeout`, `rate_limit`, `server`, `model_unavailable`, `image_failed` | ✓ | Geçici durumlar |
| `content_filtered`, `context_too_long` | ✗ | İstek/sohbet değişmeli |
| `file_too_large` (10 MB), `file_too_many` (5), `file_unsupported` | ✗ | İstemci tarafı doğrulama |

İptal edilen akışlarda hata **gönderilmez** (`cancel` kontrolü), böylece "Durdur" bir hata gibi görünmez.

## 12. Performans tasarımı

```mermaid
flowchart TB
    subgraph IDLE["1. Boştayken çizim yok"]
        i1["Olay yok → uyku"] --> i2["Başlık yalnızca değişince"]
        i2 --> i3["Zamanlayıcı yalnızca gerektiğinde<br/>(kayıt, bildirim, akış)"]
    end
    subgraph PARSE["2. Ayrıştırma önbelleği"]
        p1["MdCache anahtarı:<br/>(içerik uzunluğu, akış?)"] --> p2["Rc&lt;Parsed&gt; paylaşımı"]
        p2 --> p3["sweep(): ekran dışı girdiler atılır"]
    end
    subgraph CULL["3. Ekran dışı mesajlar çizilmez"]
        c1["Mesaj bir kez ölçülür<br/>heights: id → (anahtar, yükseklik)"] --> c2["Görünür alan dışı:<br/>aynı yükseklikte boşluk"]
        c2 --> c3["Kaydırma çubuğu sabit kalır"]
    end
    subgraph IO["4. G/Ç arka planda"]
        o1["Sohbet başına dosya"] --> o2["Yalnızca değişenler"]
        o2 --> o3["≤1,5 sn'de bir + ayrı iş parçacığı"]
    end
    subgraph IMG["5. Görseller diskte"]
        m1["blob: referansı"] --> m2["Küçültülmüş thumb gösterilir"]
        m2 --> m3["Sohbet değişince egui kopyaları bırakılır"]
    end
```

**Release profili:** `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `strip = true`.

| Teknik | Çözdüğü sorun |
| --- | --- |
| Boşta çizim kesme | Sürekli %CPU ve pil tüketimi |
| `MdCache` | Her karede tüm mesajları yeniden ayrıştırma (O(n·kare)) |
| Yükseklik önbelleği + culling | Uzun sohbetlerde çizim maliyeti |
| Ayrı `Saver` | Disk yazımının kareyi bloklaması |
| Blob + thumb | Base64 görsellerin RAM ve JSON şişirmesi |

## 13. Güvenlik ve gizlilik

- **Yerel öncelikli:** Sohbetler, ayarlar ve görseller yalnızca kullanıcının veri klasöründedir; üçüncü taraf sunucuya yalnızca seçilen sağlayıcıya yapılan istekler gider.
- **API anahtarları** `settings.json` içinde düz metin saklanır (`nim_key`, `api_key`); boşsa `NIM_API_KEY` / `SENTEZ_API_KEY` ortam değişkenleri okunur. Ayarlarda maskelenir (`show_key`).
- **Sürümleme riski:** Anahtarlar ve `.env` dosyaları `.gitignore` ile dışarıda tutulur; kimlik bilgileri depoya işlenmemelidir.
- **Dosya sınırları:** Ek başına 10 MB, mesaj başına 5 dosya; sürükle-bırak okuması `read_limited` ile sınırlıdır (11 MB).
- **Ağ:** Yalnızca HTTPS uçları (`ureq`); bağlantı zaman aşımı 15 sn, okuma zaman aşımı sohbet isteğinde 60 sn.
- **Öneri (yol haritası):** Anahtarları işletim sistemi anahtar deposuna (Keychain / Credential Manager / Secret Service) taşıma.

## 14. Kod çalıştırma sandbox'ı

Kod panelindeki **Çalıştır** düğmesi kodu geçici bir dosyaya yazar ve yerel yorumlayıcıyı çalıştırır.

```mermaid
sequenceDiagram
    participant P as Kod paneli
    participant R as Çalıştırıcı iş parçacığı
    participant C as Alt süreç (python3 / node / bash)

    P->>R: dil + kaynak kod
    R->>R: Geçici dosya yaz, çalışma dizini = temp dizin
    R->>C: Command::new(cmd).arg(dosya)<br/>stdin=null, stdout/stderr=pipe
    loop Çıktı geldikçe
        C-->>R: stdout / stderr
        R-->>P: kanal → RunState.output
    end
    alt 30 sn aşıldı
        R->>C: kill
        R-->>P: "⏱ 30 sn zaman aşımı: süreç sonlandırıldı."
    else Normal çıkış
        C-->>R: çıkış kodu
        R-->>P: RunState.code = Some(kod)
    end
```

> ⚠️ Bu bir **güvenlik sandbox'ı değildir**: kod kullanıcının yetkileriyle çalışır. Zaman aşımı, `stdin` kapatma ve ayrı çalışma dizini yalnızca kaza önleyicidir. Güvenilmeyen kodu çalıştırmadan önce okuyun.

## 15. Test stratejisi ve CI/CD

**Testler (`cargo test`)**

| Tür | Kapsam |
| --- | --- |
| Birim | Blob deposu, göç, kayıt (`Saver`), Markdown önbelleği |
| Başsız duman (`smoke.rs`) | Tam arayüzü başsız çizme · boştayken yeniden çizim isteği olmaması · ekran dışı atlama · kaydırma çubuğu tutarlılığı |

```mermaid
flowchart LR
    PUSH["push → main / PR / manuel"] --> MATRIX{"Matris"}
    MATRIX --> W["windows-latest"]
    MATRIX --> L["ubuntu-latest<br/>+ X11/Wayland/GL paketleri"]
    MATRIX --> M["macos-latest"]
    W & L & M --> T["cargo test --locked"]
    T --> B["cargo build --release --locked"]
    B --> A["upload-artifact<br/>sentez-windows / -linux / -macos<br/>(14 gün)"]
```

## 16. Tasarım kararları ve ödünleşimler

| Karar | Gerekçe | Ödünleşim |
| --- | --- | --- |
| Saf Rust + egui (WebView yok) | Küçük ikili, düşük RAM, tek dil, tarayıcı motoru bağımlılığı yok | HTML önizleme, paylaşım bağlantısı gibi web'e özgü özellikler yok |
| Anlık mod UI | Durum ile ekran arasında senkron sorunu yok; kod basit | Her karede çizim maliyeti → önbellek ve culling gerekli |
| İş parçacığı + `mpsc` (async runtime yok) | `ureq` blokajlı ve basit; `tokio` bağımlılığı gereksiz | İstek başına bir iş parçacığı (az sayıda eşzamanlı istek için uygundur) |
| Sohbet başına JSON dosyası | Artımlı kayıt, kolay yedekleme/okuma | Çok sayıda sohbette çok sayıda küçük dosya; sorgu için SQLite daha iyi olurdu |
| Düz metin anahtar | Basitlik, taşınabilirlik | OS anahtar deposu kadar güvenli değil |
| Token sayımı tahmini (`est_tokens`) | Sağlayıcıdan bağımsız, ağ gerektirmez | Gerçek kullanımdan sapabilir |
| Vikipedi ile web araması | Anahtarsız, ücretsiz | Kapsam ve güncellik sınırlı |
| Yerel çalıştırma (WASM yerine) | Gerçek ortam, sıfır ek bağımlılık | Yalıtım yok |

## 17. Bilinen sınırlar ve yol haritası

- [ ] Anahtarları işletim sistemi anahtar deposuna taşıma (`keyring`)
- [ ] Çalıştırıcıyı gerçek yalıtıma alma (Landlock / sandbox-exec / Job Objects veya WASI)
- [ ] Çok büyük geçmiş için arama dizini (SQLite FTS5 ya da `tantivy`)
- [ ] Sohbet bağlamı için token'a göre kırpma / özetleme (`context_too_long` öncesi)
- [ ] Gerçek token sayısı için `usage` alanını akıştan okuma
- [ ] Sürekli üretilen uzun metinlerde artımlı Markdown ayrıştırma
- [ ] Sağlayıcı soyutlaması için `trait Provider` (yeni uç eklemeyi kolaylaştırır)
- [ ] Erişilebilirlik: `accesskit` kapsamını genişletme
