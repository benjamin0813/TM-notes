use eframe::egui::{self, Color32, Stroke, Vec2};
use std::cell::Cell;

thread_local! {
    static DARK: Cell<bool> = const { Cell::new(true) };
    static REDUCED: Cell<bool> = const { Cell::new(false) };
}
pub(super) fn reduced_motion() -> bool {
    REDUCED.with(Cell::get)
}
pub(super) fn set_reduced_motion(value: bool) {
    REDUCED.with(|v| v.set(value));
}
pub(super) const HEADER_HEIGHT: f32 = 56.0;
pub(super) const SIDEBAR_WIDTH: f32 = 250.0;
pub(super) const COMPACT_WIDTH: f32 = 760.0;
pub(crate) fn dark() -> bool {
    DARK.with(Cell::get)
}
pub(crate) fn ink() -> Color32 {
    if dark() {
        Color32::from_rgb(228, 234, 246)
    } else {
        Color32::from_rgb(23, 32, 49)
    }
}
pub(crate) fn muted() -> Color32 {
    if dark() {
        Color32::from_rgb(123, 136, 163)
    } else {
        Color32::from_rgb(91, 104, 128)
    }
}
pub(crate) fn accent() -> Color32 {
    if dark() {
        Color32::from_rgb(61, 95, 181)
    } else {
        Color32::from_rgb(49, 78, 155)
    }
}
pub(crate) fn canvas() -> Color32 {
    if dark() {
        Color32::from_rgb(10, 14, 24)
    } else {
        Color32::from_rgb(245, 247, 252)
    }
}
pub(crate) fn paper() -> Color32 {
    canvas()
}
pub(super) fn sidebar() -> Color32 {
    if dark() {
        Color32::from_rgb(7, 10, 18)
    } else {
        canvas()
    }
}
pub(super) fn border() -> Color32 {
    if dark() {
        Color32::from_rgb(36, 47, 68)
    } else {
        Color32::from_rgb(207, 215, 230)
    }
}
pub(crate) fn soft() -> Color32 {
    if dark() {
        Color32::from_rgb(18, 25, 41)
    } else {
        Color32::from_rgb(230, 235, 247)
    }
}
pub(crate) fn pill() -> Color32 {
    blend(canvas(), accent(), 0.16)
}
pub(super) fn error_color() -> Color32 {
    if dark() {
        Color32::from_rgb(255, 155, 143)
    } else {
        Color32::from_rgb(159, 54, 39)
    }
}
pub(super) fn apply_theme(ctx: &egui::Context, is_dark: bool) {
    DARK.with(|v| v.set(is_dark));
    let mut style = (*ctx.style()).clone();
    style.override_font_id = Some(crate::markdown::ui_font(13.0));
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.visuals = if is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    style.visuals.panel_fill = canvas();
    style.visuals.window_fill = paper();
    style.visuals.override_text_color = Some(ink());
    style.visuals.selection.bg_fill = accent().gamma_multiply(0.45);
    style.visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    style.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    style.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    style.visuals.widgets.active.bg_stroke = Stroke::NONE;
    style.visuals.widgets.hovered.bg_fill = soft();
    ctx.set_style(style);
}

pub(crate) fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let a = a.to_array();
    let b = b.to_array();
    let t = t.clamp(0.0, 1.0);
    let c = |i: usize| (a[i] as f32 * (1.0 - t) + b[i] as f32 * t).round() as u8;
    Color32::from_rgba_unmultiplied(c(0), c(1), c(2), c(3))
}
