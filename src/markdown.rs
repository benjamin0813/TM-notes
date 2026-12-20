use eframe::egui::{self, text::{LayoutJob, TextFormat}, Align, Color32, FontFamily, FontId, Stroke};
use crate::app::{ink, muted, accent, soft, dark};

pub fn body_font(size: f32) -> FontId { FontId::new(size, FontFamily::Name("garamond".into())) }
pub fn display_font(size: f32) -> FontId { FontId::new(size, FontFamily::Name("fell".into())) }
pub fn ui_font(size: f32) -> FontId { FontId::new(size, FontFamily::Name("hanken".into())) }
// Use the same face and size as the surrounding text so both share a baseline.
fn inline_code_font(parent: &FontId) -> FontId {
    let name = match &parent.family {
        FontFamily::Name(n) if n.as_ref() == "garamond-bold" => "code-label-bold",
        FontFamily::Name(n) if n.as_ref() == "garamond-italic" => "code-label-italic",
        FontFamily::Name(n) if n.as_ref() == "fell" => "code-label-fell",
        _ => "code-label",
    };
    FontId::new(parent.size, FontFamily::Name(name.into()))
}
fn block_code_font(size: f32) -> FontId { FontId::new(size, FontFamily::Name("code-block".into())) }
fn bold(size: f32) -> FontId { FontId::new(size, FontFamily::Name("garamond-bold".into())) }
fn italic(size: f32) -> FontId { FontId::new(size, FontFamily::Name("garamond-italic".into())) }
fn base() -> TextFormat {
    TextFormat { font_id: body_font(21.0), color: ink(), line_height: Some(34.0), valign: Align::Center, ..Default::default() }
}
fn marker(active: bool, fmt: &TextFormat) -> TextFormat {
    TextFormat {
        font_id: ui_font(if active { 12.0 } else { 1.0 }),
        color: if active { muted() } else { Color32::TRANSPARENT },
        line_height: fmt.line_height, valign: Align::Center, ..Default::default()
    }
}
fn put(job: &mut LayoutJob, s: &str, f: &TextFormat) {
    if s.is_empty() { return; }
    if let Some(last) = job.sections.last_mut() {
        if last.format == *f && last.byte_range.end == job.text.len() {
            job.text.push_str(s);
            last.byte_range.end = job.text.len();
            return;
        }
    }
    job.append(s, 0.0, f.clone());
}
fn inline(job: &mut LayoutJob, s: &str, fmt: &TextFormat, active: bool, depth: u8) {
    if depth > 8 { put(job, s, fmt); return; }
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        if rest.starts_with('\\') {
            if let Some(ch) = rest[1..].chars().next() {
                if ch.is_ascii_punctuation() {
                    put(job, &rest[..1], &marker(active, fmt));
                    put(job, &rest[1..1+ch.len_utf8()], fmt);
                    i += 1+ch.len_utf8(); continue;
                }
            }
        }
        if rest.starts_with('[') || rest.starts_with("![") {
            let image = rest.starts_with("![");
            let start = if image { 2 } else { 1 };
            if let Some(end) = rest[start..].find("](") {
                let end = start + end;
                if let Some(close) = rest[end+2..].find(')') {
                    let close = end+2+close+1;
                    put(job, &rest[..start], &marker(active, fmt));
                    let mut link = fmt.clone();
                    link.color = accent(); link.underline = Stroke::new(1.0, accent());
                    inline(job, &rest[start..end], &link, active, depth+1);
                    put(job, &rest[end..close], &marker(active, fmt));
                    i += close; continue;
                }
            }
        }
        let mut matched = false;
        for delim in ["***", "**", "__", "~~", "==", "`", "*", "_"] {
            if !rest.starts_with(delim) { continue; }

            let start = delim.len();
            if let Some(end) = rest[start..].find(delim) {
                let end = start + end;
                if end == start { continue; }
                let mut inner = fmt.clone();
                let size = fmt.font_id.size;
                match delim {
                    "***" => { inner.font_id = bold(size); inner.italics = true; }
                    "**" | "__" => inner.font_id = bold(size),
                    "*" | "_" => inner.font_id = italic(size),
                    "~~" => inner.strikethrough = Stroke::new(1.0, muted()),
                    "==" => inner.background = if dark() { Color32::from_rgb(91, 70, 28) } else { Color32::from_rgb(235, 210, 143) },
                    "`" => { inner.font_id = inline_code_font(&fmt.font_id); inner.color = accent(); }
                    _ => {}
                }
                put(job, delim, &marker(active, fmt));
                if delim == "`" { put(job, &rest[start..end], &inner); }
                else { inline(job, &rest[start..end], &inner, active, depth+1); }
                put(job, delim, &marker(active, fmt));
                i += end + start; matched = true; break;
            }
        }
        if matched { continue; }
        if rest.starts_with('|') {
            let mut rule = fmt.clone(); rule.color = muted();
            put(job, "|", &rule); i += 1; continue;
        }
        if rest.starts_with('<') {
            if let Some(end) = rest.find('>') {
                let mut tag = fmt.clone(); tag.color = accent(); tag.font_id = inline_code_font(&fmt.font_id);
                put(job, &rest[..=end], &tag); i += end+1; continue;
            }
        }
        if rest.starts_with('#') && (i == 0 || s[..i].ends_with(char::is_whitespace)) {
            let len = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '#' || *c == '_' || *c == '-').map(char::len_utf8).sum::<usize>();
            if len > 1 {
                let mut tag = fmt.clone(); tag.color = accent();
                put(job, &rest[..len], &tag); i += len; continue;
            }
        }
        let ch = rest.chars().next().unwrap();
        put(job, &rest[..ch.len_utf8()], fmt); i += ch.len_utf8();
    }
}
fn line(job: &mut LayoutJob, s: &str, active: bool) {
    let mut f = base();
    let trimmed = s.trim_start();
    let indent = &s[..s.len()-trimmed.len()];
    put(job, indent, &f);
    let hashes = trimmed.chars().take_while(|&c| c == '#').count();
    if (1..=6).contains(&hashes) && trimmed[hashes..].starts_with(' ') {
        let size = [38.0, 32.0, 27.0, 24.0, 22.0, 21.0][hashes-1];
        f.font_id = display_font(size); f.line_height = Some(size*1.35);
        put(job, &trimmed[..hashes+1], &marker(active, &f));
        inline(job, &trimmed[hashes+1..], &f, active, 0); return;
    }
    if let Some(rest) = trimmed.strip_prefix('>') {
        let rest = rest.strip_prefix(' ').unwrap_or(rest);
        let prefix = &trimmed[..trimmed.len()-rest.len()];
        put(job, prefix, &marker(active, &f));
        f.font_id = italic(21.0); f.color = muted();
        inline(job, rest, &f, active, 0); return;
    }
    if let Some(rest) = trimmed.strip_prefix("- [ ] ").or_else(|| trimmed.strip_prefix("- [x] ")).or_else(|| trimmed.strip_prefix("- [X] ")) {
        let done = trimmed.as_bytes()[3] != b' ';
        if active { put(job, &trimmed[..6], &marker(true, &f)); }
        else {
            // Keep the source character count for cursor and selection mapping.
            let mut m = marker(false, &f); m.color = accent(); m.font_id = ui_font(13.0);
            put(job, &trimmed[..6], &m);
        }
        if done { f.strikethrough = Stroke::new(1.0, muted()); f.color = muted(); }
        inline(job, rest, &f, active, 0); return;
    }
    if trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ") {
        put(job, &trimmed[..2], &marker(active, &f));
        inline(job, &trimmed[2..], &f, active, 0); return;
    }
    let digits = trimmed.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && trimmed[digits..].starts_with(". ") {
        let mut m = f.clone(); m.color = accent();
        put(job, &trimmed[..digits+2], &m);
        inline(job, &trimmed[digits+2..], &f, active, 0); return;
    }
    if trimmed.len() >= 3 && trimmed.chars().all(|c| matches!(c, '-' | '*' | '_' | ' ')) {
        put(job, trimmed, &marker(active, &f)); return;
    }
    if indent.len() >= 4 || indent.contains('\t') {
        f.font_id = block_code_font(13.5);
    }
    inline(job, trimmed, &f, active, 0);
}

#[derive(Debug)]
pub struct CodeBlock<'a> {
    pub header: usize,
    pub header_end: usize,
    pub footer: Option<usize>,
    pub footer_end: usize,
    pub language: &'a str,
    pub content: &'a str,
    pub delimiter: char,
}

fn fence_parts(line: &str) -> Option<(char, usize, &str)> {
    let line = line.trim_start();
    let delimiter = line.chars().next()?;
    if delimiter != '\x60' && delimiter != '~' { return None; }
    let count = line.chars().take_while(|&c| c == delimiter).count();
    if count < 3 { return None; }
    Some((delimiter, count, &line[count..]))
}

pub fn code_blocks(s: &str) -> Vec<CodeBlock<'_>> {
    let mut blocks = Vec::new();
    let mut open: Option<(char, usize, usize, usize, usize, &'_ str)> = None;
    let mut byte = 0;
    let mut character = 0;
    for raw in s.split('\n') {
        let length = raw.chars().count();
        let parts = fence_parts(raw);
        if let Some((delimiter, count, header, header_end, body_start, language)) = open {
            if parts.is_some_and(|(c, n, rest)| c == delimiter && n >= count && rest.trim().is_empty()) {
                let content = &s[body_start..byte];
                let content = content.strip_suffix('\n').unwrap_or(content);
                let content = content.strip_suffix('\r').unwrap_or(content);
                blocks.push(CodeBlock { header, header_end, footer: Some(character),
                    footer_end: character + length, language, content, delimiter });
                open = None;
            }
        } else if let Some((delimiter, count, rest)) = parts {
            let language = rest.split_whitespace().next().unwrap_or("");
            let body_start = (byte + raw.len() + 1).min(s.len());
            open = Some((delimiter, count, character, character + length, body_start, language));
        }
        byte = (byte + raw.len() + 1).min(s.len());
        character += length + 1;
    }
    if let Some((delimiter, _, header, header_end, body_start, language)) = open {
        blocks.push(CodeBlock { header, header_end, footer: None,
            footer_end: s.chars().count(), language, content: &s[body_start..], delimiter });
    }
    blocks
}

fn block_format(size: f32, height: f32) -> TextFormat {
    TextFormat { font_id: block_code_font(size), color: ink(),
        line_height: Some(height), valign: Align::Center, ..Default::default() }
}

pub fn layout(s: &str, width: f32, cursor_char: usize) -> LayoutJob {
    let active_line = s.chars().take(cursor_char).filter(|&c| c == '\n').count();
    let blocks = code_blocks(s);
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    let lines: Vec<&str> = s.split('\n').collect();
    let mut offset = 0;
    for (n, raw) in lines.iter().enumerate() {
        let mut newline = base();
        if let Some(block) = blocks.iter().find(|b| offset >= b.header && offset <= b.footer.unwrap_or(b.footer_end)) {
            if offset == block.header || Some(offset) == block.footer {
                newline.line_height = Some(if offset == block.header { 32.0 } else { 22.0 });
                job.append(raw, 12.0, marker(n == active_line, &newline));
            } else {
                newline = block_format(13.5, 23.0);
                job.append(raw, 12.0, newline.clone());
            }
        } else {
            let next_is_rule = !raw.trim().is_empty() && lines.get(n+1).is_some_and(|next| {
                let t = next.trim(); t.len() >= 1 && (t.bytes().all(|b| b == b'=') || t.bytes().all(|b| b == b'-'))
            });
            if next_is_rule {
                let level = if lines[n+1].trim_start().starts_with('=') { 38.0 } else { 32.0 };
                let mut heading = base(); heading.font_id = display_font(level); heading.line_height = Some(level*1.35);
                inline(&mut job, raw, &heading, n == active_line, 0);
            } else {
                line(&mut job, raw, n == active_line);
            }
        }
        if n+1 < lines.len() { put(&mut job, "\n", &newline); }
        offset += raw.chars().count() + 1;
    }
    job
}

fn cursor_rect(galley: &egui::Galley, index: usize, origin: egui::Pos2) -> egui::Rect {
    let mut cursor = egui::text::CCursor::new(index);
    cursor.prefer_next_row = true;
    galley.pos_from_ccursor(cursor).translate(origin.to_vec2())
}

fn block_bounds(galley: &egui::Galley, block: &CodeBlock<'_>, origin: egui::Pos2, width: f32) -> (egui::Rect, egui::Rect, Option<egui::Rect>) {
    let header = cursor_rect(galley, block.header, origin);
    let footer = block.footer.map(|i| cursor_rect(galley, i, origin));
    let bottom = footer.unwrap_or_else(|| cursor_rect(galley, block.footer_end, origin)).bottom();
    let bounds = egui::Rect::from_min_max(egui::pos2(origin.x, header.top()), egui::pos2(origin.x + width, bottom));
    let header = egui::Rect::from_min_max(bounds.min, egui::pos2(bounds.right(), header.bottom()));
    let footer = footer.map(|r| egui::Rect::from_min_max(egui::pos2(bounds.left(), r.top()), bounds.max));
    (bounds, header, footer)
}

pub fn code_shapes(galley: &egui::Galley, origin: egui::Pos2, clip: egui::Rect, width: f32) -> Vec<egui::Shape> {
    let mut shapes = Vec::new();
    for block in code_blocks(&galley.job.text) {
        let (bounds, header, footer) = block_bounds(galley, &block, origin, width);
        if !bounds.intersects(clip) { continue; }
        // Keep the original corners when the block is partially scrolled out of view.
        shapes.push(egui::Shape::rect_filled(bounds.intersect(clip), 9, soft()));
        if header.intersects(clip) {
            shapes.push(egui::Shape::rect_filled(header.intersect(clip), egui::CornerRadius { nw: 9, ne: 9, sw: 0, se: 0 }, crate::app::canvas()));
        }
        if let Some(footer) = footer {
            if footer.intersects(clip) {
                shapes.push(egui::Shape::rect_filled(footer.intersect(clip), egui::CornerRadius { nw: 0, ne: 0, sw: 9, se: 9 }, crate::app::canvas()));
            }
        }
    }
    for row in &galley.rows {
        let mut run: Option<egui::Rect> = None;
        let flush = |run: &mut Option<egui::Rect>, shapes: &mut Vec<egui::Shape>| {
            if let Some(r) = run.take() {
                let r = r.expand2(egui::vec2(3.0, 1.0)).translate(origin.to_vec2()).intersect(clip);
                if r.is_positive() { shapes.push(egui::Shape::rect_filled(r, 4, soft())); }
            }
        };
        for glyph in &row.glyphs {
            let format = &galley.job.sections[glyph.section_index as usize].format;
            if matches!(&format.font_id.family, FontFamily::Name(name) if name.as_ref().starts_with("code-label")) {
                let center = glyph.pos.y - glyph.font_ascent + glyph.font_height * 0.5;
                let height = glyph.font_height * 0.88;
                let r = egui::Rect::from_min_max(egui::pos2(glyph.pos.x, center-height*0.5),
                    egui::pos2(glyph.max_x(), center+height*0.5));
                run = Some(run.map_or(r, |previous| previous.union(r)));
            } else { flush(&mut run, &mut shapes); }
        }
        flush(&mut run, &mut shapes);
    }
    shapes
}

pub fn code_controls(ui: &mut egui::Ui, galley: &egui::Galley, origin: egui::Pos2,
    clip: egui::Rect, width: f32, editor_id: egui::Id, cursor_char: usize) {
    let painter = ui.painter().with_clip_rect(clip);
    for block in code_blocks(&galley.job.text) {
        let (_, header, footer) = block_bounds(galley, &block, origin, width);
        if header.intersects(clip) {
            if cursor_char < block.header || cursor_char > block.header_end {
                let label = if block.language.is_empty() { "Código".to_owned() } else { format!("Código · {}", block.language) };
                let label_clip = egui::Rect::from_min_max(header.min, egui::pos2((header.right()-86.0).max(header.left()), header.bottom())).intersect(clip);
                painter.with_clip_rect(label_clip).text(header.left_center()+egui::vec2(12.0, 0.0),
                    egui::Align2::LEFT_CENTER, label, ui_font(13.0), muted());
            }
            if width >= 140.0 {
                let button = egui::Rect::from_min_max(
                    egui::pos2(header.right()-79.0, header.center().y-11.0),
                    egui::pos2(header.right()-8.0, header.center().y+11.0));
                let visible = button.intersect(clip);
                if visible.is_positive() {
                    let id = editor_id.with(("copy-code", block.header));
                    let response = ui.interact(visible, id, egui::Sense::click()).on_hover_text("Copiar código");
                    let copied_id = id.with("copied");
                    if response.clicked() {
                        ui.ctx().copy_text(block.content.to_owned());
                        let now = ui.input(|i| i.time);
                        ui.ctx().data_mut(|d| d.insert_temp(copied_id, now));
                    }
                    let now = ui.input(|i| i.time);
                    let copied = ui.ctx().data(|d| d.get_temp::<f64>(copied_id)).is_some_and(|t| now-t < 1.5);
                    if copied { ui.ctx().request_repaint_after(std::time::Duration::from_millis(1500)); }
                    painter.rect_filled(button, 6, if response.hovered() { soft() } else { Color32::TRANSPARENT });
                    painter.text(button.center(), egui::Align2::CENTER_CENTER, if copied { "Copiado" } else { "Copiar" }, ui_font(13.0), accent());
                }
            }
        }
        if let Some(footer) = footer {
            let end = block.footer.unwrap_or(0);
            if footer.intersects(clip) && (cursor_char < end || cursor_char > block.footer_end) {
                painter.text(footer.left_center()+egui::vec2(12.0, 0.0), egui::Align2::LEFT_CENTER,
                    std::iter::repeat(block.delimiter).take(3).collect::<String>(), FontId::new(13.0, FontFamily::Monospace), muted());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_preserves_markdown_and_unicode() {
        for s in ["# Título\n**negritas** y *cursiva*", "> cita\n- [x] tarea", "\x60\x60\x60rust\nfn main() {}\n\x60\x60\x60", "[área](https://example.org) <nota>", "~~tachado~~ ==marca=="] {
            assert_eq!(layout(s, 500.0, 0).text, s);
        }
    }
    #[test]
    fn code_blocks_keep_language_and_copy_content() {
        let s = "antes\n\x60\x60\x60rust\nhola\nmundo\n\x60\x60\x60\ndespués";
        let blocks = code_blocks(s);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].language, "rust");
        assert_eq!(blocks[0].content, "hola\nmundo");
        assert!(blocks[0].footer.is_some());
    }
    #[test]
    fn inline_code_keeps_parent_size_and_face() {
        for size in [16.0, 21.0, 38.0] {
            let parent = body_font(size);
            let label = inline_code_font(&parent);
            assert_eq!(label.size, parent.size);
            assert_eq!(label.family, FontFamily::Name("code-label".into()));
        }
        let heading = display_font(38.0);
        assert_eq!(inline_code_font(&heading).family, FontFamily::Name("code-label-fell".into()));
    }
    #[test]
    fn unfinished_and_long_fences() {
        let blocks = code_blocks("\x60\x60\x60\x60python\n\x60\x60\x60\nx\n\x60\x60\x60\x60\n~~~js\nx");
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].content, "\x60\x60\x60\nx");
        assert!(blocks[1].footer.is_none());
    }
}
