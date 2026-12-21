//! Renk paleti (siyah-beyaz, açık/koyu), yazı tipleri ve genel görsel ayarlar.
use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Pal {
    pub dark: bool,
    pub bg: Color32,
    pub side: Color32,
    pub surface: Color32,
    pub hover: Color32,
    pub line: Color32,
    pub panel: Color32,
    pub fg: Color32,
    pub muted: Color32,
    pub ink: Color32,
    pub ink_fg: Color32,
    pub red: Color32,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

impl Pal {
    pub fn new(dark: bool) -> Pal {
        if dark {
            Pal {
                dark,
                bg: rgb(0x21, 0x21, 0x21),
                side: rgb(0x18, 0x18, 0x18),
                surface: rgb(0x2c, 0x2c, 0x2c),
                hover: rgb(0x38, 0x38, 0x38),
                line: rgb(0x3d, 0x3d, 0x3d),
                panel: rgb(0x2b, 0x2b, 0x2b),
                fg: rgb(0xf2, 0xf2, 0xf2),
                muted: rgb(0xa3, 0xa3, 0xa3),
                ink: rgb(0xf2, 0xf2, 0xf2),
                ink_fg: rgb(0x17, 0x17, 0x17),
                red: rgb(0xef, 0x44, 0x44),
            }
        } else {
            Pal {
                dark,
                bg: rgb(0xff, 0xff, 0xff),
                side: rgb(0xf7, 0xf7, 0xf7),
                surface: rgb(0xf4, 0xf4, 0xf4),
                hover: rgb(0xec, 0xec, 0xec),
                line: rgb(0xe5, 0xe5, 0xe5),
                panel: rgb(0xff, 0xff, 0xff),
                fg: rgb(0x0d, 0x0d, 0x0d),
                muted: rgb(0x73, 0x73, 0x73),
                ink: rgb(0x0d, 0x0d, 0x0d),
                ink_fg: rgb(0xff, 0xff, 0xff),
                red: rgb(0xef, 0x44, 0x44),
            }
        }
    }
    pub fn alpha(c: Color32, a: u8) -> Color32 {
        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
    }
}

pub fn medium() -> FontFamily {
    FontFamily::Name("medium".into())
}
pub fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}
pub fn italic() -> FontFamily {
    FontFamily::Name("italic".into())
}
pub fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn font_m(size: f32) -> FontId {
    FontId::new(size, medium())
}
pub fn font_sb(size: f32) -> FontId {
    FontId::new(size, semibold())
}
pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn setup_fonts(ctx: &egui::Context) {
    let mut fd = FontDefinitions::default();
    let add = |fd: &mut FontDefinitions, name: &str, bytes: &'static [u8]| {
        fd.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add(&mut fd, "Inter", include_bytes!("../assets/fonts/Inter-Regular.ttf"));
    add(&mut fd, "InterMedium", include_bytes!("../assets/fonts/Inter-Medium.ttf"));
    add(&mut fd, "InterSemiBold", include_bytes!("../assets/fonts/Inter-SemiBold.ttf"));
    add(&mut fd, "InterItalic", include_bytes!("../assets/fonts/Inter-Italic.ttf"));

    let fallback: Vec<String> = fd.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let with = |first: &str| {
        let mut v = vec![first.to_owned()];
        v.extend(fallback.iter().cloned());
        v
    };
    fd.families.insert(FontFamily::Proportional, with("Inter"));
    fd.families.insert(medium(), with("InterMedium"));
    fd.families.insert(semibold(), with("InterSemiBold"));
    fd.families.insert(italic(), with("InterItalic"));
    // Monospace: varsayılan (Hack) + Inter yedeği (Türkçe karakterler için)
    fd.families.entry(FontFamily::Monospace).or_default().push("Inter".to_owned());
    ctx.set_fonts(fd);
}

pub fn apply(ctx: &egui::Context, p: &Pal) {
    let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = p.panel;
    v.extreme_bg_color = p.bg;
    v.faint_bg_color = p.surface;
    v.window_stroke = egui::Stroke::new(1.0_f32, p.line);
    v.override_text_color = Some(p.fg);
    v.selection.bg_fill = p.ink;
    v.selection.stroke = egui::Stroke::new(1.0_f32, p.ink_fg);
    v.hyperlink_color = p.fg;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, p.line);
    v.widgets.noninteractive.bg_fill = p.bg;
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.bg_stroke = egui::Stroke::NONE;
        w.expansion = 0.0;
    }
    v.widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
    v.widgets.hovered.weak_bg_fill = p.hover;
    v.widgets.active.weak_bg_fill = p.hover;
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 12],
        blur: 40,
        spread: 0,
        color: Color32::from_black_alpha(if p.dark { 140 } else { 46 }),
    };
    v.popup_shadow = v.window_shadow;
    v.menu_corner_radius = egui::CornerRadius::same(16);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.scroll = egui::style::ScrollStyle {
            bar_width: 6.0,
            floating: true,
            floating_width: 4.0,
            floating_allocated_width: 0.0,
            handle_min_length: 28.0,
            foreground_color: false,
            dormant_background_opacity: 0.0,
            active_background_opacity: 0.0,
            interact_background_opacity: 0.0,
            dormant_handle_opacity: 0.0,
            active_handle_opacity: 0.45,
            interact_handle_opacity: 0.7,
            ..egui::style::ScrollStyle::floating()
        };
    });
}
