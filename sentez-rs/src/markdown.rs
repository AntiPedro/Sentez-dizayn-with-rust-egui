//! Markdown → egui. Kod blokları sohbette dosya kartı olarak gösterilir (tıklayınca sağ panelde açılır).
use crate::codeblocks::{lang_label, segments, CodeFile, Seg};
use crate::theme::*;
use crate::ui::*;
use egui::text::{LayoutJob, TextFormat};
use egui::*;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

#[derive(Clone, Default)]
struct Run {
    text: String,
    bold: bool,
    italic: bool,
    code: bool,
    strike: bool,
    link: bool,
    caret: bool,
}

enum Block {
    Para(Vec<Run>),
    Heading(u8, Vec<Run>),
    List { ordered: bool, start: u64, items: Vec<Vec<Block>> },
    Quote(Vec<Block>),
    Rule,
    Table { head: Vec<Vec<Run>>, rows: Vec<Vec<Vec<Run>>> },
    Code(String),
}

#[derive(Default, Clone, Copy)]
struct St {
    bold: bool,
    italic: bool,
    strike: bool,
    link: bool,
}

fn inline_event(ev: Event, st: &mut St, runs: &mut Vec<Run>) {
    let mk = |t: &str, st: &St, code: bool| Run { text: t.to_string(), bold: st.bold, italic: st.italic, code, strike: st.strike, link: st.link, caret: false };
    match ev {
        Event::Text(t) => runs.push(mk(&t, st, false)),
        Event::Code(t) => runs.push(mk(&t, st, true)),
        Event::SoftBreak | Event::HardBreak => runs.push(mk("\n", st, false)),
        Event::Html(t) | Event::InlineHtml(t) => runs.push(mk(&t, st, false)),
        Event::Start(Tag::Strong) => st.bold = true,
        Event::End(TagEnd::Strong) => st.bold = false,
        Event::Start(Tag::Emphasis) => st.italic = true,
        Event::End(TagEnd::Emphasis) => st.italic = false,
        Event::Start(Tag::Strikethrough) => st.strike = true,
        Event::End(TagEnd::Strikethrough) => st.strike = false,
        Event::Start(Tag::Link { .. }) => st.link = true,
        Event::End(TagEnd::Link) => st.link = false,
        Event::TaskListMarker(done) => runs.push(mk(if done { "☑ " } else { "☐ " }, st, false)),
        _ => {}
    }
}

fn inline(it: &mut Parser, end: fn(&TagEnd) -> bool) -> Vec<Run> {
    let mut st = St::default();
    let mut runs = vec![];
    while let Some(ev) = it.next() {
        if let Event::End(t) = &ev {
            if end(t) {
                break;
            }
        }
        inline_event(ev, &mut st, &mut runs);
    }
    runs
}

fn flush(loose: &mut Vec<Run>, out: &mut Vec<Block>) {
    if !loose.is_empty() {
        out.push(Block::Para(std::mem::take(loose)));
    }
}

fn blocks(it: &mut Parser, end: fn(&TagEnd) -> bool) -> Vec<Block> {
    let mut out = vec![];
    let mut loose = vec![];
    let mut st = St::default();
    while let Some(ev) = it.next() {
        match ev {
            Event::End(t) if end(&t) => break,
            Event::Start(Tag::Paragraph) => {
                flush(&mut loose, &mut out);
                let r = inline(it, |t| matches!(t, TagEnd::Paragraph));
                out.push(Block::Para(r));
            }
            Event::Start(Tag::Heading { level, .. }) => {
                flush(&mut loose, &mut out);
                let r = inline(it, |t| matches!(t, TagEnd::Heading(_)));
                out.push(Block::Heading(level as u8, r));
            }
            Event::Start(Tag::BlockQuote(_)) => {
                flush(&mut loose, &mut out);
                out.push(Block::Quote(blocks(it, |t| matches!(t, TagEnd::BlockQuote(_)))));
            }
            Event::Start(Tag::CodeBlock(_)) => {
                flush(&mut loose, &mut out);
                let mut s = String::new();
                for e in it.by_ref() {
                    match e {
                        Event::Text(t) => s.push_str(&t),
                        Event::End(TagEnd::CodeBlock) => break,
                        _ => {}
                    }
                }
                out.push(Block::Code(s));
            }
            Event::Start(Tag::List(start)) => {
                flush(&mut loose, &mut out);
                let mut items = vec![];
                while let Some(e) = it.next() {
                    match e {
                        Event::Start(Tag::Item) => items.push(blocks(it, |t| matches!(t, TagEnd::Item))),
                        Event::End(TagEnd::List(_)) => break,
                        _ => {}
                    }
                }
                out.push(Block::List { ordered: start.is_some(), start: start.unwrap_or(1), items });
            }
            Event::Start(Tag::Table(_)) => {
                flush(&mut loose, &mut out);
                let (mut head, mut rows, mut cur) = (vec![], vec![], vec![]);
                while let Some(e) = it.next() {
                    match e {
                        Event::Start(Tag::TableHead) | Event::Start(Tag::TableRow) => cur = vec![],
                        Event::End(TagEnd::TableHead) => head = std::mem::take(&mut cur),
                        Event::End(TagEnd::TableRow) => rows.push(std::mem::take(&mut cur)),
                        Event::Start(Tag::TableCell) => cur.push(inline(it, |t| matches!(t, TagEnd::TableCell))),
                        Event::End(TagEnd::Table) => break,
                        _ => {}
                    }
                }
                out.push(Block::Table { head, rows });
            }
            Event::Rule => {
                flush(&mut loose, &mut out);
                out.push(Block::Rule);
            }
            Event::Start(Tag::HtmlBlock) | Event::End(TagEnd::HtmlBlock) => {}
            other => inline_event(other, &mut st, &mut loose),
        }
    }
    flush(&mut loose, &mut out);
    out
}

fn parse(text: &str) -> Vec<Block> {
    let mut it = Parser::new_ext(text, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS);
    blocks(&mut it, |_| false)
}

fn runs_job(p: &Pal, runs: &[Run], size: f32, color: Color32, semibold_all: bool, width: f32, line_h: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    for r in runs {
        let (fid, bg) = if r.code {
            (mono(size * 0.88), p.surface)
        } else if r.bold || semibold_all {
            (font_sb(size), Color32::TRANSPARENT)
        } else if r.italic {
            (FontId::new(size, italic()), Color32::TRANSPARENT)
        } else {
            (font(size), Color32::TRANSPARENT)
        };
        let mut fmt = TextFormat {
            font_id: fid,
            color,
            background: bg,
            line_height: Some(line_h),
            italics: false,
            ..Default::default()
        };
        if r.link {
            fmt.underline = Stroke::new(1.0_f32, p.muted);
        }
        if r.strike {
            fmt.strikethrough = Stroke::new(1.0_f32, color);
        }
        if r.caret {
            fmt.font_id = font(size * 0.55);
            fmt.valign = Align::Center;
            let t = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f32()).unwrap_or(0.0) * 5.0).sin() * 0.5 + 0.5;
            fmt.color = Pal::alpha(p.fg, (90.0 + 165.0 * t) as u8);
        }
        job.append(&r.text, 0.0, fmt);
    }
    job
}

fn draw_runs(ui: &mut Ui, p: &Pal, runs: &[Run], size: f32, color: Color32, semibold_all: bool) {
    let job = runs_job(p, runs, size, color, semibold_all, ui.available_width(), size * 28.0 / 15.0);
    ui.add(Label::new(job).wrap());
}

fn draw_blocks(ui: &mut Ui, p: &Pal, bl: &[Block], size: f32, color: Color32) {
    for (i, b) in bl.iter().enumerate() {
        match b {
            Block::Para(r) => {
                if i > 0 {
                    ui.add_space(12.0);
                }
                draw_runs(ui, p, r, size, color, false);
            }
            Block::Heading(l, r) => {
                let (s, top) = if *l <= 2 { (20.0, 24.0) } else { (17.0, 20.0) };
                ui.add_space(if i == 0 { 0.0 } else { top });
                draw_runs(ui, p, r, s, p.fg, true);
                ui.add_space(8.0);
            }
            Block::List { ordered, start, items } => {
                ui.add_space(if i == 0 { 0.0 } else { 12.0 });
                for (n, item) in items.iter().enumerate() {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.add_space(6.0);
                        let marker = if *ordered { format!("{}.", start + n as u64) } else { "•".to_string() };
                        let (r, _) = ui.allocate_exact_size(vec2(22.0, size * 28.0 / 15.0), Sense::hover());
                        ui.painter().text(pos2(r.left() + 2.0, r.center().y), Align2::LEFT_CENTER, marker, font(size), p.muted);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 6.0;
                            draw_blocks(ui, p, item, size, color);
                        });
                    });
                    ui.add_space(6.0);
                }
            }
            Block::Quote(inner) => {
                ui.add_space(if i == 0 { 0.0 } else { 16.0 });
                Frame::new().fill(p.surface).corner_radius(cr(16.0)).inner_margin(Margin::symmetric(16, 12)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    draw_blocks(ui, p, inner, size, p.muted);
                });
                ui.add_space(16.0);
            }
            Block::Rule => {
                ui.add_space(20.0);
                hline(ui, p.line);
                ui.add_space(20.0);
            }
            Block::Table { head, rows } => {
                ui.add_space(if i == 0 { 0.0 } else { 16.0 });
                Frame::new().stroke(Stroke::new(1.0_f32, p.line)).corner_radius(cr(16.0)).inner_margin(Margin::same(0)).show(ui, |ui| {
                    ScrollArea::horizontal().id_salt(ui.next_auto_id()).show(ui, |ui| {
                        Grid::new(ui.next_auto_id()).spacing(vec2(0.0, 0.0)).show(ui, |ui| {
                            for h in head {
                                Frame::new().fill(p.side).inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| {
                                    ui.add(Label::new(runs_job(p, h, 14.0, p.fg, true, 360.0, 22.0)).wrap());
                                });
                            }
                            ui.end_row();
                            for r in rows {
                                for c in r {
                                    Frame::new().inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| {
                                        ui.add(Label::new(runs_job(p, c, 14.0, p.fg, false, 360.0, 22.0)).wrap());
                                    });
                                }
                                ui.end_row();
                            }
                        });
                    });
                });
                ui.add_space(16.0);
            }
            Block::Code(code) => {
                ui.add_space(if i == 0 { 0.0 } else { 12.0 });
                Frame::new().fill(p.side).stroke(Stroke::new(1.0_f32, p.line)).corner_radius(cr(12.0)).inner_margin(Margin::same(12)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(Label::new(rt(code.trim_end(), mono(13.0), p.fg)).wrap());
                });
            }
        }
    }
}

/// Düz Markdown metni (kod bloğu olmayan parça).
pub fn render_text(ui: &mut Ui, p: &Pal, text: &str, size: f32, caret: bool) {
    let mut bl = parse(text);
    if caret {
        let run = Run { text: "●".into(), caret: true, ..Default::default() };
        match bl.last_mut() {
            Some(Block::Para(r)) => {
                r.push(Run { text: " ".into(), ..Default::default() });
                r.push(run)
            }
            _ => bl.push(Block::Para(vec![run])),
        }
    }
    draw_blocks(ui, p, &bl, size, p.fg);
}

fn file_card(ui: &mut Ui, p: &Pal, f: &CodeFile, writing: bool, active: bool) -> Response {
    let w = ui.available_width().min(448.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 66.0), Sense::click());
    let resp = hand(resp);
    ui.painter().rect_filled(rect, cr(16.0), if resp.hovered() { p.hover } else { p.side });
    ui.painter().rect_stroke(rect, cr(16.0), Stroke::new(1.0_f32, if active { Pal::alpha(p.fg, 100) } else { p.line }), StrokeKind::Inside);
    let ib = Rect::from_min_size(pos2(rect.left() + 14.0, rect.center().y - 20.0), vec2(40.0, 40.0));
    ui.painter().rect_filled(ib, cr(12.0), p.surface);
    ui.painter().rect_stroke(ib, cr(12.0), Stroke::new(1.0_f32, p.line), StrokeKind::Inside);
    let ir = Rect::from_center_size(ib.center(), Vec2::splat(18.0));
    if writing {
        spinner(ui, ir, p.muted);
    } else {
        paint_icon(ui, ir, "file-code", p.fg);
    }
    let tx = ib.right() + 12.0;
    ui.painter().text(pos2(tx, rect.center().y - 9.0), Align2::LEFT_CENTER, &f.name, font_m(14.0), p.fg);
    let lines = if f.code.is_empty() { 0 } else { f.code.split('\n').count() };
    let sub = format!("{} · {}", lang_label(&f.lang), if writing { "yazılıyor…".to_string() } else { format!("{lines} satır") });
    ui.painter().text(pos2(tx, rect.center().y + 9.0), Align2::LEFT_CENTER, sub, font(12.0), p.muted);
    let col = if resp.hovered() { p.fg } else { p.muted };
    paint_icon(ui, Rect::from_center_size(pos2(rect.right() - 22.0, rect.center().y), Vec2::splat(15.0)), if active { "panel-right-open" } else { "chevron-right" }, col);
    ui.painter().text(pos2(rect.right() - 36.0, rect.center().y), Align2::RIGHT_CENTER, if active { "Açık" } else { "Aç" }, font(12.0), col);
    resp
}

/// Asistan mesajının gövdesi. Tıklanan kod dosyasının sırasını döndürür.
pub fn render_message(ui: &mut Ui, p: &Pal, content: &str, streaming: bool, files: &[CodeFile], active_file: Option<usize>) -> Option<usize> {
    let segs = segments(content);
    let mut clicked = None;
    let mut code_i = 0usize;
    let n = segs.len();
    for (si, s) in segs.iter().enumerate() {
        match s {
            Seg::Text(t) => {
                if t.trim().is_empty() {
                    continue;
                }
                render_text(ui, p, t, 15.0, streaming && si == n - 1);
            }
            Seg::Code { open, code, lang } => {
                let idx = code_i;
                code_i += 1;
                ui.add_space(12.0);
                if let Some(f) = files.get(idx) {
                    if file_card(ui, p, f, *open, active_file == Some(idx)).clicked() {
                        clicked = Some(idx);
                    }
                } else {
                    let _ = (code, lang);
                }
                ui.add_space(12.0);
            }
        }
    }
    clicked
}
