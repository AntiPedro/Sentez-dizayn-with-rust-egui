# Sentez — Rust + egui

[Sentez](https://github.com/AntiPedro/Sentez-site) yapay zeka sohbet arayüzünün **saf Rust** ile yeniden yazılmış masaüstü sürümü.

- **HTML yok, WebView yok, tarayıcı motoru yok.** Arayüzün her pikseli [`egui`](https://github.com/emilk/egui) ile çizilir (`eframe` + OpenGL).
- Lucide ikonları SVG olarak gömülüdür ve `resvg` ile (yine saf Rust) çizilir; yazı tipi Inter'dir.
- Tek bir yerel çalıştırılabilir dosya üretir (Windows / macOS / Linux).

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

Sohbetler, ayarlar ve tercihler kullanıcı veri klasöründeki `Sentez/` altında JSON olarak saklanır
(`~/.local/share/Sentez`, `%APPDATA%\Sentez`, `~/Library/Application Support/Sentez`). Ayarlar → Veriler'de tam yol görünür.

API anahtarları yalnızca bu dosyalarda tutulur; ortam değişkeni olarak `NIM_API_KEY` / `SENTEZ_API_KEY` de okunur.

## Yapı

```
src/
  main.rs          pencere + kare döngüsü
  app.rs           durum, sohbet mantığı, dallar, kalıcılık
  api.rs           SSE akışı, web araması, görsel, model listesi (ayrı iş parçacıkları)
  mock.rs          demo modu yanıtları
  markdown.rs      pulldown-cmark → egui
  highlight.rs     sözdizimi renklendirici
  codeblocks.rs    kod bloklarını / dosya adlarını ayıklama
  theme.rs, ui.rs  renkler, yazı tipleri, elle çizilen bileşenler
  view_*.rs        kenar çubuğu, sohbet, kod paneli, ayarlar, arama
assets/            Inter yazı tipi + Lucide SVG ikonları
```

## Lisanslar

Inter (SIL OFL 1.1) ve Lucide (ISC) kullanılmıştır. Ayrıntı için `THIRD_PARTY_NOTICES.md`.
