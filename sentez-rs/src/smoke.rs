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
    let tmp = std::env::temp_dir().join(format!("sentez-test-{}", uid()));
    std::fs::create_dir_all(&tmp).unwrap();
    std::env::set_var("XDG_DATA_HOME", &tmp);
    std::env::set_var("HOME", &tmp);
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
    app.persist(100.0, true);
    assert!(data_dir().join("chats.json").exists());
    // dar pencere
    let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(520.0, 600.0))), time: Some(t + 1.0), ..Default::default() };
    let _ = ctx.run(raw, |c| app.frame(c));
}
