//! Başsız duman testi: arayüzü gerçek bir pencere olmadan birçok senaryoda döndürür.
use crate::app::*;
use crate::model::*;
use egui::*;

fn frame(app: &mut App, ctx: &Context, t: &mut f64, events: Vec<Event>) {
    *t += 0.05;
    let raw = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 820.0))),
        time: Some(*t),
        events,
        ..Default::default()
    };
    let _ = ctx.run(raw, |c| app.frame(c));
}

#[test]
fn smoke() {
    use_temp_data_dir();
    let ctx = Context::default();
    let mut app = App::with_ctx(&ctx);
    let mut t = 0.0;
    for _ in 0..3 {
        frame(&mut app, &ctx, &mut t, vec![]);
    }
    // gönder (demo mod) ve akışı bekle
    app.send(&ctx, "python ile fibonacci fonksiyonu yaz".into(), vec![]);
    for _ in 0..400 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        frame(&mut app, &ctx, &mut t, vec![]);
        if !app.active_streaming() {
            break;
        }
    }
    assert!(!app.active_streaming(), "akış bitmedi");
    for _ in 0..3 {
        frame(&mut app, &ctx, &mut t, vec![]);
    }
    let c = app.active_conv().unwrap().clone();
    assert_eq!(c.messages.len(), 2);
    assert!(c.messages[1].content.contains("```python"), "{}", c.messages[1].content);
    assert!(app.panel.is_some(), "kod paneli açılmalı");

    // ikinci mesaj: markdown listesi + tablo
    app.send(&ctx, "en iyi yöntemler neler".into(), vec![]);
    for _ in 0..500 {
        std::thread::sleep(std::time::Duration::from_millis(8));
        frame(&mut app, &ctx, &mut t, vec![]);
        if !app.active_streaming() {
            break;
        }
    }
    // yeniden üret -> dal
    let last = app.active_conv().unwrap().messages.last().unwrap().id.clone();
    app.regenerate(&ctx, &last);
    for _ in 0..500 {
        std::thread::sleep(std::time::Duration::from_millis(8));
        frame(&mut app, &ctx, &mut t, vec![]);
        if !app.active_streaming() {
            break;
        }
    }
    let c = app.active_conv().unwrap();
    assert_eq!(c.forks.values().next().map(|f| f.variants.len()), Some(2));
    app.switch_branch(&c.messages[c.messages.len() - 2].id.clone(), 0);
    frame(&mut app, &ctx, &mut t, vec![]);

    // menüler ve pencereler
    for tab in [SettingsTab::General, SettingsTab::Appearance, SettingsTab::Instructions, SettingsTab::Usage, SettingsTab::Api, SettingsTab::Data, SettingsTab::About] {
        app.settings_open = true;
        app.settings_tab = tab;
        frame(&mut app, &ctx, &mut t, vec![]);
        frame(&mut app, &ctx, &mut t, vec![]);
    }
    app.settings.theme = ThemeMode::Dark;
    app.settings_open = false;
    frame(&mut app, &ctx, &mut t, vec![]);
    app.search_open = true;
    app.search_q = "fibonacci".into();
    frame(&mut app, &ctx, &mut t, vec![]);
    frame(&mut app, &ctx, &mut t, vec![]);
    app.search_open = false;
    app.plus_menu = true;
    app.model_menu = true;
    app.model_sub = Some(Sub::Effort);
    app.export_menu = true;
    frame(&mut app, &ctx, &mut t, vec![]);
    frame(&mut app, &ctx, &mut t, vec![]);
    app.model_sub = Some(Sub::Model);
    frame(&mut app, &ctx, &mut t, vec![]);
    app.add_folder("Deneme");
    let id = app.convs[0].id.clone();
    app.conv_menu = Some((id.clone(), Rect::from_min_size(pos2(200.0, 200.0), vec2(28.0, 28.0))));
    frame(&mut app, &ctx, &mut t, vec![]);
    app.conv_menu = None;
    app.edit = Some((app.convs[0].messages[0].id.clone(), "düzenle".into()));
    frame(&mut app, &ctx, &mut t, vec![]);
    app.edit = None;
    // görsel modu
    app.new_chat(None);
    frame(&mut app, &ctx, &mut t, vec![]);
    app.settings.api_provider = Provider::Sentez;
    app.refresh_models(&ctx);
    app.set_image_mode(true);
    app.send(&ctx, "gün batımı".into(), vec![]);
    for _ in 0..300 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        frame(&mut app, &ctx, &mut t, vec![]);
        if !app.active_streaming() {
            break;
        }
    }
    frame(&mut app, &ctx, &mut t, vec![]);
    assert!(app.active_conv().unwrap().messages[1].image.is_some());
    // görsel diske alınmış olmalı, sohbet dosyasında base64 olmamalı
    let img = app.active_conv().unwrap().messages[1].image.clone().unwrap();
    assert!(img.starts_with(BLOB), "üretilen görsel blob olmalı: {}", &img[..img.len().min(40)]);
    let cid = app.active.clone().unwrap();
    app.persist(100.0, true);
    app.saver.flush();
    assert!(conv_path(&cid).exists());
    assert!(!std::fs::read_to_string(conv_path(&cid)).unwrap().contains("base64"));

    // boştayken: kaydedilecek bir şey kalmadı, önbellek yalnızca görünenleri tutuyor
    assert!(!app.has_unsaved());
    frame(&mut app, &ctx, &mut t, vec![]);
    frame(&mut app, &ctx, &mut t, vec![]);
    assert!(!app.heights.is_empty(), "mesaj yükseklikleri ölçülmüş olmalı");

    // silinen sohbetin dosyası kaldırılır
    app.delete_conv(&cid);
    app.persist(200.0, true);
    app.saver.flush();
    assert!(!conv_path(&cid).exists());
    // dar pencere
    let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(520.0, 600.0))), time: Some(t + 1.0), ..Default::default() };
    let _ = ctx.run(raw, |c| app.frame(c));
}

fn idle_delay(app: &mut App, ctx: &Context, t: &mut f64) -> std::time::Duration {
    *t += 0.05;
    let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 820.0))), time: Some(*t), ..Default::default() };
    let out = ctx.run(raw, |c| app.frame(c));
    let d = out.viewport_output.values().map(|v| v.repaint_delay).min().unwrap_or(std::time::Duration::MAX);
    if d < std::time::Duration::from_secs(60) && std::env::var("SENTEZ_DEBUG_REPAINT").is_ok() {
        eprintln!("repaint nedenleri: {:?}", ctx.repaint_causes());
    }
    d
}

/// Pencere başlığı komutu her karede yeniden çizim istiyordu; boştaki uygulama artık çizim istememeli.
#[test]
fn idle_app_requests_no_repaint() {
    use_temp_data_dir();
    let ctx = Context::default();
    let mut app = App::with_ctx(&ctx);
    let mut t = 0.0;
    // başlangıç kareleri (tema, yazı tipi, ilk yerleşim) ve kayıt zamanlayıcısı otursun
    for _ in 0..80 {
        idle_delay(&mut app, &ctx, &mut t);
    }
    // Odaklı metin kutusunun imleç yanıp sönmesi egui'nin meşru (saniyede ~2) çizim isteğidir; onu hariç tutmak için odağı bırak.
    app.focus_input = false;
    ctx.memory_mut(|m| m.surrender_focus(egui::Id::new("composer_input")));
    idle_delay(&mut app, &ctx, &mut t);
    let d = idle_delay(&mut app, &ctx, &mut t);
    assert!(d > std::time::Duration::from_secs(60), "boşta sürekli çizim isteniyor: {d:?}");

    // sohbet açıkken de aynı
    app.send(&ctx, "merhaba".into(), vec![]);
    for _ in 0..600 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        idle_delay(&mut app, &ctx, &mut t);
        if !app.active_streaming() {
            break;
        }
    }
    for _ in 0..80 {
        idle_delay(&mut app, &ctx, &mut t);
    }
    app.focus_input = false;
    ctx.memory_mut(|m| m.surrender_focus(egui::Id::new("composer_input")));
    idle_delay(&mut app, &ctx, &mut t);
    let d = idle_delay(&mut app, &ctx, &mut t);
    assert!(d > std::time::Duration::from_secs(60), "sohbet açıkken boşta çizim isteniyor: {d:?}");
    assert!(!app.has_unsaved());
}

/// Uzun sohbette ekran dışı mesajlar atlanır ama toplam yükseklik (kaydırma çubuğu) değişmez.
#[test]
fn offscreen_messages_are_skipped_without_changing_layout() {
    use_temp_data_dir();
    let ctx = Context::default();
    let mut app = App::with_ctx(&ctx);
    let mut t = 0.0;
    let mut conv = Conversation { id: "uzun".into(), title: "Uzun".into(), created_at: 1, updated_at: 1, ..Default::default() };
    for i in 0..80 {
        let role = if i % 2 == 0 { Role::User } else { Role::Assistant };
        let mut m = Message::new(role, format!("mesaj {i}\n\n- madde bir\n- madde iki\n\nuzun bir paragraf ").repeat(3));
        m.id = format!("m{i}");
        conv.messages.push(m);
    }
    app.convs.push(conv);
    app.select("uzun");
    // ilk geçiş: her şey ölçülür ve çizilir
    for _ in 0..3 {
        frame(&mut app, &ctx, &mut t, vec![]);
    }
    assert!(app.heights.len() >= 79, "ölçülen: {}", app.heights.len());
    let before = app.content_h;
    // başa kaydır, birkaç kare çiz: atlama devreye girer
    let scroll = vec![Event::MouseWheel { unit: MouseWheelUnit::Point, delta: vec2(0.0, 100000.0), modifiers: Modifiers::NONE }];
    frame(&mut app, &ctx, &mut t, scroll);
    for _ in 0..4 {
        frame(&mut app, &ctx, &mut t, vec![]);
    }
    let after = app.content_h;
    assert!(before > 1000.0, "içerik yüksekliği ölçülmedi: {before}");
    assert!((after - before).abs() < 1.0, "toplam yükseklik değişti: {before} -> {after}");
    assert!(app.culled > 20, "ekran dışı mesajlar atlanmadı: {}", app.culled);
    // önbellek yalnızca görünür mesajları tutar
    assert!(app.md.len_for_test() < 40, "ayrıştırma önbelleği ekran dışını tutuyor: {}", app.md.len_for_test());
}
