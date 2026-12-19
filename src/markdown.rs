use eframe::egui::{self, text::{LayoutJob, TextFormat}, Color32, FontFamily, FontId, Stroke};
use crate::app::{ink, muted, accent, soft, dark};

pub fn body_font(size: f32) -> FontId { FontId::new(size, FontFamily::Name("garamond".into())) }
pub fn display_font(size: f32) -> FontId { FontId::new(size, FontFamily::Name("fell".into())) }
pub fn ui_font(size: f32) -> FontId { FontId::new(size, FontFamily::Name("hanken".into())) }
fn bold(size: f32) -> FontId { FontId::new(size, FontFamily::Name("garamond-bold".into())) }
fn italic(size: f32) -> FontId { FontId::new(size, FontFamily::Name("garamond-italic".into())) }
fn base() -> TextFormat {
    TextFormat { font_id: body_font(21.0), color: ink(), line_height: Some(34.0), ..Default::default() }
}
fn marker(active: bool, fmt: &TextFormat) -> TextFormat {
    TextFormat {
        font_id: ui_font(if active { 12.0 } else { 1.0 }),
        color: if active { muted() } else { Color32::TRANSPARENT },
        line_height: fmt.line_height, ..Default::default()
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
                    "`" => { inner.font_id = FontId::new(17.0, FontFamily::Monospace); /* Rounded code backgrounds are painted behind the editor. */ }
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
                let mut tag = fmt.clone(); tag.color = accent(); tag.font_id = FontId::new(17.0, FontFamily::Monospace);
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
fn line(job: &mut LayoutJob, s: &str, active: bool, fenced: &mut bool) {
    let mut f = base();
    let trimmed = s.trim_start();
    let indent = &s[..s.len()-trimmed.len()];
    if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
        *fenced = !*fenced;
        put(job, s, &marker(active, &f)); return;
    }
    if *fenced {
        f.font_id = FontId::new(17.5, FontFamily::Monospace);
        f.line_height = Some(29.0);
        put(job, s, &f); return;
    }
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
        f.font_id = FontId::new(17.5, FontFamily::Monospace);
    }
    inline(job, trimmed, &f, active, 0);
}
pub fn layout(s: &str, width: f32, cursor_char: usize) -> LayoutJob {
    let active_line = s.chars().take(cursor_char).filter(|&c| c == '\n').count();
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    let mut fenced = false;
    let lines: Vec<&str> = s.split('\n').collect();
    for (n, raw) in lines.iter().enumerate() {
        let next_is_rule = !fenced && !raw.trim().is_empty() && lines.get(n+1).is_some_and(|next| {
            let t = next.trim(); t.len() >= 1 && (t.bytes().all(|b| b == b'=') || t.bytes().all(|b| b == b'-'))
        });
        if next_is_rule {
            let level = if lines[n+1].trim_start().starts_with('=') { 38.0 } else { 32.0 };
            let mut heading = base(); heading.font_id = display_font(level); heading.line_height = Some(level*1.35);
            inline(&mut job, raw, &heading, n == active_line, 0);
        } else {
            line(&mut job, raw, n == active_line, &mut fenced);
        }
        if n+1 < lines.len() { put(&mut job, "\n", &base()); }
    }
    job
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_preserves_markdown_and_unicode() {
        for s in ["# Título\n**negritas** y *cursiva*", "> cita\n- [x] tarea", "```rust\nfn main() {}\n```", "[área](https://example.org) <nota>", "~~tachado~~ ==marca=="] {
            assert_eq!(layout(s, 500.0, 0).text, s);
        }
    }
}

/// Paint compact, rounded code backgrounds using the actual glyph metrics.
/// The editor retains every source character for selection and caret positioning.
pub fn code_shapes(galley: &egui::Galley, origin: egui::Pos2, clip: egui::Rect, width: f32) -> Vec<egui::Shape> {
    let mut shapes = Vec::new();
    let mut block: Option<egui::Rect> = None;
    let flush = |block: &mut Option<egui::Rect>, shapes: &mut Vec<egui::Shape>| {
        if let Some(rect) = block.take() {
            let rect = rect.intersect(clip);
            if rect.is_positive() { shapes.push(egui::Shape::rect_filled(rect, 8, soft())); }
        }
    };
    for row in &galley.rows {
        let mut run: Option<egui::Rect> = None;
        let mut block_row = false;
        for glyph in &row.glyphs {
            let format = &galley.job.sections[glyph.section_index as usize].format;
            let code = format.font_id.family == FontFamily::Monospace;
            let is_block = code && format.font_id.size > 17.1;
            block_row |= is_block;
            if code && !is_block {
                let center = glyph.pos.y - glyph.font_ascent + glyph.font_height * 0.5;
                let height = glyph.font_height * 0.90;
                let r = egui::Rect::from_min_max(
                    egui::pos2(glyph.pos.x, center - height * 0.5),
                    egui::pos2(glyph.max_x(), center + height * 0.5));
                run = Some(run.map_or(r, |previous| previous.union(r)));
            } else if let Some(r) = run.take() {
                let r = r.expand2(egui::vec2(3.0, 1.0)).translate(origin.to_vec2()).intersect(clip);
                if r.is_positive() { shapes.push(egui::Shape::rect_filled(r, 4, soft())); }
            }
        }
        if let Some(r) = run.take() {
            let r = r.expand2(egui::vec2(3.0, 1.0)).translate(origin.to_vec2()).intersect(clip);
            if r.is_positive() { shapes.push(egui::Shape::rect_filled(r, 4, soft())); }
        }
        if row.glyphs.is_empty() && block.is_some() { block_row = true; }
        if block_row {
            let r = egui::Rect::from_min_max(
                origin + egui::vec2(0.0, row.rect.top()),
                origin + egui::vec2(width.max(1.0), row.rect.bottom()));
            block = Some(block.map_or(r, |previous| previous.union(r)));
        } else { flush(&mut block, &mut shapes); }
    }
    flush(&mut block, &mut shapes);
    shapes
}
