//! Ortak, elle çizilen arayüz parçaları (ikonlar, düğmeler, menüler, anahtarlar...).
use crate::icon_data;
use crate::theme::*;
use egui::*;

pub fn rr(x: f32) -> u8 {
    x.round().clamp(0.0, 255.0) as u8
}
pub fn cr(x: f32) -> CornerRadius {
    CornerRadius::same(rr(x))
}

pub fn paint_icon(ui: &Ui, rect: Rect, name: &str, color: Color32) {
    Image::from_bytes(format!("bytes://i-{name}.svg"), icon_data::bytes(name)).tint(color).paint_at(ui, rect);
}

pub fn paint_icon_rot(ui: &Ui, rect: Rect, name: &str, color: Color32, angle: f32) {
    Image::from_bytes(format!("bytes://i-{name}.svg"), icon_data::bytes(name))
        .tint(color)
        .rotate(angle, Vec2::splat(0.5))
        .paint_at(ui, rect);
}

pub fn spinner(ui: &Ui, rect: Rect, color: Color32) {
    let t = ui.input(|i| i.time) as f32;
    paint_icon_rot(ui, rect, "loader-circle", color, t * 6.0);
    ui.ctx().request_repaint();
}

pub fn icon(ui: &mut Ui, name: &str, size: f32, color: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_icon(ui, rect, name, color);
    resp
}

pub fn hand(r: Response) -> Response {
    if r.hovered() {
        r.ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
    r
}

pub fn text_size(ui: &Ui, s: &str, font: FontId) -> Vec2 {
    ui.fonts(|f| f.layout_no_wrap(s.to_owned(), font, Color32::WHITE).size())
}

pub fn rt(s: impl Into<String>, font: FontId, color: Color32) -> RichText {
    RichText::new(s.into()).font(font).color(color)
}

/// Yuvarlak ikon düğmesi (üst çubuk, mesaj eylemleri vb.)
pub fn icon_btn(ui: &mut Ui, p: &Pal, name: &str, box_sz: f32, icon_sz: f32, active: bool, hover_bg: Color32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(box_sz), Sense::click());
    let resp = hand(resp);
    if active || resp.hovered() {
        ui.painter().rect_filled(rect, cr(box_sz / 2.0), if active { hover_bg } else { hover_bg });
    }
    let col = if resp.hovered() || active { p.fg } else { p.muted };
    paint_icon(ui, Rect::from_center_size(rect.center(), Vec2::splat(icon_sz)), name, col);
    resp
}

/// Yuvarlatılmış kare ikon düğmesi
pub fn icon_btn_sq(ui: &mut Ui, p: &Pal, name: &str, box_sz: f32, icon_sz: f32, radius: f32, active: bool, always_fg: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(box_sz), Sense::click());
    let resp = hand(resp);
    if active || resp.hovered() {
        ui.painter().rect_filled(rect, cr(radius), p.hover);
    }
    let col = if resp.hovered() || active || always_fg { p.fg } else { p.muted };
    paint_icon(ui, Rect::from_center_size(rect.center(), Vec2::splat(icon_sz)), name, col);
    resp
}

#[derive(Clone, Copy)]
pub struct BtnStyle {
    pub bg: Color32,
    pub fg: Color32,
    pub border: Option<Color32>,
    pub hover_bg: Color32,
    pub radius: f32,
}

impl BtnStyle {
    pub fn primary(p: &Pal) -> Self {
        BtnStyle { bg: p.ink, fg: p.ink_fg, border: None, hover_bg: Pal::alpha(p.ink, 225), radius: 12.0 }
    }
    pub fn outline(p: &Pal) -> Self {
        BtnStyle { bg: Color32::TRANSPARENT, fg: p.fg, border: Some(p.line), hover_bg: p.surface, radius: 12.0 }
    }
    pub fn danger(p: &Pal) -> Self {
        BtnStyle { bg: Color32::TRANSPARENT, fg: p.red, border: Some(Pal::alpha(p.red, 90)), hover_bg: Pal::alpha(p.red, 22), radius: 12.0 }
    }
    pub fn ghost(p: &Pal) -> Self {
        BtnStyle { bg: Color32::TRANSPARENT, fg: p.fg, border: None, hover_bg: p.hover, radius: 12.0 }
    }
    pub fn round(mut self) -> Self {
        self.radius = 255.0;
        self
    }
}

pub fn button(ui: &mut Ui, label: &str, icon_name: Option<&str>, font: FontId, st: BtnStyle, pad_x: f32, h: f32, enabled: bool) -> Response {
    let ts = text_size(ui, label, font.clone());
    let isz = font.size + 2.0;
    let gap = 6.0;
    let mut w = pad_x * 2.0 + ts.x;
    if icon_name.is_some() {
        w += isz + if label.is_empty() { 0.0 } else { gap };
    }
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), if enabled { Sense::click() } else { Sense::hover() });
    let resp = if enabled { hand(resp) } else { resp };
    let op = if enabled { 1.0 } else { 0.4 };
    let bg = if resp.hovered() && enabled { st.hover_bg } else { st.bg };
    ui.painter().rect_filled(rect, cr(st.radius), bg.gamma_multiply(op));
    if let Some(b) = st.border {
        ui.painter().rect_stroke(rect, cr(st.radius), Stroke::new(1.0_f32, b.gamma_multiply(op)), StrokeKind::Inside);
    }
    let fg = st.fg.gamma_multiply(op);
    let mut x = rect.left() + pad_x;
    if let Some(n) = icon_name {
        paint_icon(ui, Rect::from_center_size(pos2(x + isz / 2.0, rect.center().y), Vec2::splat(isz)), n, fg);
        x += isz + if label.is_empty() { 0.0 } else { gap };
    }
    if !label.is_empty() {
        ui.painter().text(pos2(x, rect.center().y), Align2::LEFT_CENTER, label, font, fg);
    }
    resp
}

/// Açılır menü satırı
pub fn menu_item(ui: &mut Ui, p: &Pal, icon_name: Option<&str>, label: &str, active: bool, danger: bool, trailing: Option<&str>) -> Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 36.0), Sense::click());
    let resp = hand(resp);
    if resp.hovered() {
        ui.painter().rect_filled(rect, cr(12.0), p.hover);
    } else if active {
        ui.painter().rect_filled(rect, cr(12.0), p.surface);
    }
    let col = if danger { p.red } else { p.fg };
    let mut x = rect.left() + 12.0;
    if let Some(n) = icon_name {
        paint_icon(ui, Rect::from_center_size(pos2(x + 8.0, rect.center().y), Vec2::splat(16.0)), n, if danger { p.red } else { p.muted });
        x += 28.0;
    }
    ui.painter().text(pos2(x, rect.center().y), Align2::LEFT_CENTER, label, font(14.0), col);
    if let Some(t) = trailing {
        if t == "check" {
            paint_icon(ui, Rect::from_center_size(pos2(rect.right() - 20.0, rect.center().y), Vec2::splat(15.0)), "check", p.fg);
        } else if t == "dot" {
            ui.painter().circle_filled(pos2(rect.right() - 18.0, rect.center().y), 3.0, p.ink);
        } else {
            ui.painter().text(pos2(rect.right() - 12.0, rect.center().y), Align2::RIGHT_CENTER, t, font(13.0), p.muted);
        }
    }
    resp
}

/// Açılır panel çerçevesi (Area içinde)
pub fn popup_area<R>(ctx: &Context, id: Id, pos: Pos2, pivot: Align2, width: f32, p: &Pal, radius: f32, f: impl FnOnce(&mut Ui) -> R) -> Response {
    Area::new(id)
        .order(Order::Foreground)
        .fixed_pos(pos)
        .pivot(pivot)
        .constrain(true)
        .show(ctx, |ui| {
            Frame::new()
                .fill(p.panel)
                .stroke(Stroke::new(1.0_f32, p.line))
                .corner_radius(cr(radius))
                .inner_margin(Margin::same(6))
                .shadow(ui.style().visuals.popup_shadow)
                .show(ui, |ui| {
                    ui.set_width(width - 12.0);
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    f(ui)
                });
        })
        .response
}

/// Bir tıklama verilen alanların dışında mı oldu?
pub fn clicked_outside(ctx: &Context, rects: &[Rect]) -> bool {
    ctx.input(|i| {
        if i.pointer.any_pressed() {
            if let Some(pos) = i.pointer.interact_pos() {
                return !rects.iter().any(|r| r.contains(pos));
            }
        }
        false
    })
}

pub fn toggle(ui: &mut Ui, p: &Pal, on: &mut bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(44.0, 24.0), Sense::click());
    let resp_h = hand(resp.clone());
    if resp_h.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(resp.id, *on, 0.15);
    let bg = if *on { p.ink } else { p.hover };
    ui.painter().rect_filled(rect, cr(12.0), bg);
    let x = egui::lerp((rect.left() + 12.0)..=(rect.right() - 12.0), t);
    ui.painter().circle_filled(pos2(x, rect.center().y), 9.0, if *on { p.ink_fg } else { p.bg });
    resp
}

pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, p: &Pal, cur: &mut T, opts: &[(T, &str)]) -> bool {
    let mut changed = false;
    let h = 32.0;
    let widths: Vec<f32> = opts.iter().map(|(_, l)| text_size(ui, l, font_m(13.0)).x + 24.0).collect();
    let total: f32 = widths.iter().sum::<f32>() + 4.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, h + 4.0), Sense::hover());
    ui.painter().rect_filled(rect, cr(12.0), p.surface);
    ui.painter().rect_stroke(rect, cr(12.0), Stroke::new(1.0_f32, p.line), StrokeKind::Inside);
    let mut x = rect.left() + 2.0;
    for (i, (v, label)) in opts.iter().enumerate() {
        let r = Rect::from_min_size(pos2(x, rect.top() + 2.0), vec2(widths[i], h));
        let resp = hand(ui.interact(r, ui.id().with(("seg", i, *label)), Sense::click()));
        let active = *cur == *v;
        if active {
            ui.painter().rect_filled(r, cr(10.0), p.bg);
            ui.painter().rect_stroke(r, cr(10.0), Stroke::new(1.0_f32, Pal::alpha(p.line, 160)), StrokeKind::Inside);
        }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, *label, font_m(13.0), if active || resp.hovered() { p.fg } else { p.muted });
        if resp.clicked() && !active {
            *cur = *v;
            changed = true;
        }
        x += widths[i];
    }
    changed
}

/// Çerçeveli tek satırlık metin kutusu
pub fn field(ui: &mut Ui, p: &Pal, text: &mut String, hint: &str, width: f32, password: bool, monospace: bool) -> Response {
    let id = ui.next_auto_id();
    let focused = ui.ctx().memory(|m| m.has_focus(id.with("te")));
    let frame = Frame::new()
        .fill(p.bg)
        .stroke(Stroke::new(1.0_f32, if focused { Pal::alpha(p.fg, 110) } else { p.line }))
        .corner_radius(cr(12.0))
        .inner_margin(Margin::symmetric(12, 8));
    frame
        .show(ui, |ui| {
            ui.set_width(width - 24.0);
            let f = if monospace { mono(13.0) } else { font(14.0) };
            ui.add(
                TextEdit::singleline(text)
                    .id(id.with("te"))
                    .frame(false)
                    .password(password)
                    .hint_text(RichText::new(hint).color(Pal::alpha(p.muted, 200)).font(f.clone()))
                    .font(f)
                    .desired_width(f32::INFINITY),
            )
        })
        .inner
}

pub fn hline(ui: &mut Ui, color: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(r, 0.0, color);
}

pub fn full_width_rect(ui: &Ui, h: f32) -> Rect {
    Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), h))
}
