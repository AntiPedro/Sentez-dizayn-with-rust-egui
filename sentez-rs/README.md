# Sentez — Rust + egui

[Sentez](https://github.com/AntiPedro/Sentez-site) yapay zeka sohbet arayüzünün **saf Rust** ile yeniden yazılmış masaüstü sürümü.

- **HTML yok, WebView yok, tarayıcı motoru yok.** Arayüzün her pikseli [`egui`](https://github.com/emilk/egui) ile çizilir (`eframe` + OpenGL).
- Lucide ikonları SVG olarak gömülüdür ve `resvg` ile (yine saf Rust) çizilir; yazı tipi Inter'dir.
- Tek bir yerel çalıştırılabilir dosya üretir (Windows / macOS / Linux).

> 📐 Mimari ayrıntıları için [Sistem Tasarımı](../docs/SYSTEM_DESIGN.md) dokümanına bakın (iş parçacığı modeli, SSE akışı, kalıcılık, performans, kararlar).

## Çalıştırma

```bash
cargo run --release
```

Linux'ta X11 ya da Wayland oturumu yeterlidir (ek geliştirme paketi gerekmez).

## Neler var?

| Özellik | Durum |
| --- | --- |
| Siyah-beyaz açık / koyu / sistem teması, yazı boyutu | ✅ |
| Çoklu sohbet, yeniden adlandırma, silme, sabitleme, klasörler, tarihe göre gruplama | ✅ |
| `Ctrl/Cmd + K` ile sohbet ve mesaj içinde arama (sabitlenen / klasör filtreleri) | ✅ |
| Akışlı (SSE) sohbet — **NVIDIA NIM** ve **Sentez API** (OpenAI uyumlu), muhakeme akışı | ✅ |
| Sentez → NIM model eşlemesi (Snap / Flow / Wave), model seçici + **çaba kadranı** | ✅ |
| API anahtarı yoksa **demo mod** (sahte, akışlı yanıtlar) | ✅ |
| Mesaj kopyalama, düzenleyip yeniden gönderme, yeniden üretme, durdurma | ✅ |
| **Cevap dalları** (`‹ 1/2 ›`) | ✅ |
| Markdown (başlık, liste, tablo, alıntı, satır içi kod …) | ✅ |
| Kod, sohbette **dosya kartı** olarak; sağ panelde renklendirilmiş, dosya sekmeleri, indir / kopyala | ✅ |
| Panelde **Çalıştır**: yerel `python3` / `node` / `bash` ile (30 sn zaman aşımı) | ✅ |
| Dosya / fotoğraf ekleme (diyalog, sürükle-bırak), metin dosyalarından soru sorma | ✅ |
| Web'de arama (Vikipedi kaynakları, yanıtın altında listelenir) | ✅ |
| Görsel oluşturma (Sentez API; demo modda örnek görsel) | ✅ |
| Kullanım sayacı ve 14 günlük grafik, dışa aktarma (MD / JSON / TXT) | ✅ |
| Ayarlar penceresi (Genel, Görünüm, Talimatlar, Kullanım, API, Veriler, Kısayollar) | ✅ |

### Webde olup burada bulunmayanlar

Bunlar tarayıcı teknolojisine bağlı olduğu için (HTML/WebView yasağı gereği) taşınmadı:

- Kod panelinde HTML/SVG **canlı önizleme** (bir tarayıcı motoru gerektirir).
- Wasmer (WebAssembly) sandbox'ı — yerine yukarıdaki yerel çalıştırma konuldu.
- Paylaşım bağlantısı (içeriği URL'ye gömüp web sitesinde açan akış).
- Sesli giriş / sesli okuma, PDF ve DOCX'ten metin çıkarma, "Ajan" araçları (GitHub, sandbox terminali).

## Veri nerede?

Veriler kullanıcı veri klasöründeki `Sentez/` altında saklanır
(`~/.local/share/Sentez`, `%APPDATA%\Sentez`, `~/Library/Application Support/Sentez`). Ayarlar → Veriler'de tam yol görünür.

```
Sentez/
  settings.json, meta.json   ayarlar ve arayüz tercihleri
  chats/<id>.json            her sohbet ayrı dosya (yalnızca değişen yazılır)
  blobs/                     eklenen / üretilen görseller (içeriğe göre adlandırılır)
  thumbs/                    ekranda göstermek için küçültülmüş görseller (silinse yeniden üretilir)
```

Eski sürümdeki tek dosyalı `chats.json` ilk açılışta otomatik taşınır ve `chats.json.bak` olarak bırakılır
(her şeyin yolunda olduğunu gördükten sonra silebilirsin). Hiçbir sohbetin kullanmadığı görseller açılışta temizlenir.

API anahtarları yalnızca bu dosyalarda tutulur; ortam değişkeni olarak `NIM_API_KEY` / `SENTEZ_API_KEY` de okunur.

## Performans notları

- **Boştayken çizim yok.** Pencere başlığı yalnızca değişince gönderilir (`ViewportCommand::Title` her çağrıda yeniden çizim ister). Animasyon, akış ya da kayıt zamanlayıcısı yoksa uygulama bir sonraki olaya kadar uyur.
- **Mesaj ayrıştırma önbelleği** (`markdown::MdCache`): Markdown ve kod bloğu çıkarımı mesaj başına bir kez yapılır; her karenin sonunda ekranda olmayanlar bellekten atılır.
- **Ekran dışı mesajlar çizilmez.** Bir mesaj bir kez ölçülür; sonra görünür alanın dışındayken aynı yükseklikte boşlukla yer tutulur (kaydırma çubuğu değişmez).
- **Kayıt arka planda.** Sohbet başına ayrı dosya, yalnızca değişenler, en fazla 1,5 sn'de bir; disk yazımı ayrı iş parçacığında (`model::Saver`). Ayarlar/tercihler JSON'a çevrilmeden doğrudan `PartialEq` ile karşılaştırılır.
- **Görseller RAM'de değil diskte.** Ekler ve üretilen görseller `blob:` referansı olarak tutulur; ekranda küçültülmüş sürümü gösterilir, sohbet değişince egui'deki kopyaları bırakılır. API'ye gönderirken istek iş parçacığında diskten okunur.
- Release profili: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `strip`.

## Test

```bash
cargo test
```

Birim testleri (blob deposu, göç, kayıt, Markdown önbelleği) ve başsız duman testleri (tam arayüz, boştayken çizim isteği olmaması, ekran dışı atlama) içerir.

## Yapı

```
src/
  main.rs          pencere + kare döngüsü
  app.rs           durum, sohbet mantığı, dallar, kayıt zamanlaması
  model.rs         veri tipleri, sohbet dosyaları, blob deposu, arka plan yazıcısı
  api.rs           SSE akışı, web araması, görsel, model listesi (ayrı iş parçacıkları)
  mock.rs          demo modu yanıtları
  markdown.rs      pulldown-cmark → egui, ayrıştırma önbelleği
  highlight.rs     sözdizimi renklendirici
  codeblocks.rs    kod bloklarını / dosya adlarını ayıklama
  theme.rs, ui.rs  renkler, yazı tipleri, elle çizilen bileşenler
  view_chat/       mod.rs (üst çubuk, karşılama) · messages.rs (mesaj listesi) · composer.rs (yazma alanı, seçiciler)
  view_*.rs        kenar çubuğu, kod paneli, ayarlar, arama
  smoke.rs         başsız arayüz testleri
assets/            Inter yazı tipi + Lucide SVG ikonları
```

## Lisanslar

Inter (SIL OFL 1.1) ve Lucide (ISC) kullanılmıştır. Ayrıntı için `THIRD_PARTY_NOTICES.md`.
