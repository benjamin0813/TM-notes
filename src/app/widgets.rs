use super::*;

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Plus,
    Folder,
    Open,
    Save,
    Search,
    Note,
    Close,
    Settings,
    Trash,
}
pub(super) fn drop_zone(
    ui: &egui::Ui,
    response: &egui::Response,
    target: &mut Option<DropTarget>,
    zone: DropTarget,
    dragging: bool,
) {
    if response.contains_pointer() {
        if dragging {
            ui.painter().rect_stroke(
                response.rect,
                6,
                Stroke::new(1.5_f32, accent()),
                egui::StrokeKind::Inside,
            );
        }
        *target = Some(zone);
    }
}

pub(super) struct TreeOptions<'a> {
    pub(super) workspace: &'a Workspace,
    pub(super) selected_note: Option<&'a str>,
    pub(super) linked: bool,
    pub(super) dragging: bool,
}
struct TreeOutput<'a> {
    action: &'a mut Option<TreeAction>,
    target: &'a mut Option<DropTarget>,
}
pub(super) fn render_tree(
    ui: &mut egui::Ui,
    options: TreeOptions<'_>,
    query: &str,
    action: &mut Option<TreeAction>,
    target: &mut Option<DropTarget>,
) {
    let query = query.trim().to_lowercase();
    let visible = matching_folders(options.workspace, &query);
    let mut output = TreeOutput { action, target };
    render_tree_inner(ui, &options, None, &query, 0, &visible, &mut output);
}

pub(super) fn matching_folders(workspace: &Workspace, query: &str) -> HashSet<String> {
    let mut visible = HashSet::new();
    if query.is_empty() {
        return visible;
    }
    let mut starts: Vec<&str> = workspace
        .folders
        .iter()
        .filter(|f| f.name.to_lowercase().contains(query))
        .map(|f| f.id.as_str())
        .collect();
    starts.extend(
        workspace
            .notes
            .iter()
            .filter(|n| {
                n.title.to_lowercase().contains(query) || n.body.to_lowercase().contains(query)
            })
            .filter_map(|n| n.folder_id.as_deref()),
    );
    let parents: std::collections::HashMap<&str, Option<&str>> = workspace
        .folders
        .iter()
        .map(|f| (f.id.as_str(), f.parent_id.as_deref()))
        .collect();
    for start in starts {
        let mut current = Some(start);
        while let Some(id) = current {
            if !visible.insert(id.to_owned()) {
                break;
            }
            current = parents.get(id).copied().flatten();
        }
    }
    visible
}

fn render_tree_inner(
    ui: &mut egui::Ui,
    options: &TreeOptions<'_>,
    parent: Option<&str>,
    query: &str,
    depth: usize,
    visible: &HashSet<String>,
    output: &mut TreeOutput<'_>,
) {
    let workspace = options.workspace;
    let selected_note = options.selected_note;
    let linked = options.linked;
    let dragging = options.dragging;
    for folder in workspace
        .folders
        .iter()
        .filter(|f| f.parent_id.as_deref() == parent)
        .filter(|f| query.is_empty() || visible.contains(&f.id))
    {
        let id = folder.id.clone();
        let header =
            egui::CollapsingHeader::new(RichText::new(&folder.name).size(14.0).color(ink()))
                .id_salt(format!("folder-{linked}-{id}"))
                .default_open(true)
                .show(ui, |ui| {
                    let child_query =
                        if !query.is_empty() && folder.name.to_lowercase().contains(query) {
                            ""
                        } else {
                            query
                        };
                    render_tree_inner(
                        ui,
                        options,
                        Some(&id),
                        child_query,
                        depth + 1,
                        visible,
                        output,
                    );
                });
        link_cursor(ui, &header.header_response);
        drop_zone(
            ui,
            &header.header_response,
            output.target,
            DropTarget {
                folder: Some(id.clone()),
                linked,
            },
            dragging,
        );
        if !linked && header.header_response.clicked() {
            *output.action = Some(TreeAction::Select(Item::Folder(id.clone())));
        }
        header.header_response.context_menu(|ui| {
            if linked {
                if menu_entry(ui, Icon::Folder, "Nueva subcarpeta") {
                    *output.action = Some(TreeAction::LinkedFolder(Some(id.clone())));
                }
            } else {
                if menu_entry(ui, Icon::Plus, "Nueva nota") {
                    *output.action = Some(TreeAction::NewNote(id.clone()));
                }
                if menu_entry(ui, Icon::Folder, "Nueva subcarpeta") {
                    *output.action = Some(TreeAction::NewFolder(id.clone()));
                }
                ui.separator();
                if menu_entry(ui, Icon::Note, "Seleccionar / renombrar") {
                    *output.action = Some(TreeAction::Select(Item::Folder(id.clone())));
                }
                if menu_entry(ui, Icon::Trash, "Eliminar") {
                    *output.action = Some(TreeAction::Delete(Item::Folder(id.clone())));
                }
            }
        });
    }
    let query = query.trim().to_lowercase();
    for (row_index, note) in workspace
        .notes
        .iter()
        .filter(|n| n.folder_id.as_deref() == parent)
        .filter(|n| {
            query.is_empty()
                || n.title.to_lowercase().contains(&query)
                || n.body.to_lowercase().contains(&query)
        })
        .enumerate()
    {
        ui.horizontal(|ui| {
            ui.add_space((depth as f32 * 8.0).min(24.0));
            let selected = selected_note == Some(note.id.as_str());
            let id = ui.make_persistent_id(("note", linked, &note.id));
            let title = if note.title.trim().is_empty() {
                "Sin título"
            } else {
                &note.title
            };
            let response = tree_note_button(ui, title, selected, id, row_index);
            if response.drag_started() {
                *output.action = Some(TreeAction::StartDrag(DragNote {
                    id: note.id.clone(),
                    linked,
                }));
            } else if response.clicked() && !linked {
                *output.action = Some(TreeAction::Select(Item::Note(note.id.clone())));
            }
            drop_zone(
                ui,
                &response,
                output.target,
                DropTarget {
                    folder: note.folder_id.clone(),
                    linked,
                },
                false,
            );
            if !linked {
                response.context_menu(|ui| {
                    if menu_entry(ui, Icon::Note, "Abrir / renombrar") {
                        *output.action = Some(TreeAction::Select(Item::Note(note.id.clone())));
                    }
                    if menu_entry(ui, Icon::Trash, "Eliminar") {
                        *output.action = Some(TreeAction::Delete(Item::Note(note.id.clone())));
                    }
                });
            }
        });
    }
}
fn menu_entry(ui: &mut egui::Ui, glyph: Icon, label: &str) -> bool {
    let clicked = action_button(ui, glyph, label, false);
    if clicked {
        ui.close_menu();
    }
    clicked
}
// CSS timing curves used by the prototype, sampled by solving the x component.
fn bezier(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let curve = |u: f32, a: f32, b: f32| {
        let v = 1.0 - u;
        3.0 * v * v * u * a + 3.0 * v * u * u * b + u * u * u
    };
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..16 {
        let mid = (lo + hi) * 0.5;
        if curve(mid, x1, x2) < t {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    curve((lo + hi) * 0.5, y1, y2)
}
fn spring(t: f32) -> f32 {
    bezier(t, 0.3, 1.2, 0.5, 1.0)
}
fn ease_out(t: f32) -> f32 {
    bezier(t, 0.16, 1.0, 0.3, 1.0)
}

// Retain the current value when the pointer reverses direction mid-transition.
pub(crate) fn motion(ui: &egui::Ui, id: egui::Id, on: bool, duration: f64, elastic: bool) -> f32 {
    if reduced_motion() {
        return if on { 1.0 } else { 0.0 };
    }
    let now = ui.input(|i| i.time);
    let target = if on { 1.0_f32 } else { 0.0_f32 };
    let key = id.with("motion");
    let (start, from, to) = ui.ctx().data_mut(|d| {
        let (start, from, to) = d
            .get_temp::<(f64, f32, f32)>(key)
            .unwrap_or((now, 0.0, 0.0));
        if to != target {
            let t = ((now - start) / duration) as f32;
            let k = if elastic { spring(t) } else { ease_out(t) };
            let current = from + (to - from) * k;
            let next = (now, current, target);
            d.insert_temp(key, next);
            next
        } else {
            (start, from, to)
        }
    });
    if from == to {
        return to;
    }
    let t = ((now - start) / duration).clamp(0.0, 1.0) as f32;
    if t < 1.0 {
        ui.ctx().request_repaint();
    }
    from + (to - from) * if elastic { spring(t) } else { ease_out(t) }
}
pub(crate) fn link_cursor(ui: &egui::Ui, response: &egui::Response) {
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}
// Rounded, feathered light follows the pointer without hard rectangular edges.
// Paint effects with the same rounded outline as their button, with a one-pixel
// coverage ramp at the edge. Rectangular painter clips cannot mask rounded corners.
fn rounded_effect(
    ui: &egui::Ui,
    rect: egui::Rect,
    radius: f32,
    rgb: [u8; 3],
    opacity: impl Fn(egui::Pos2) -> f32,
) {
    if !rect.is_positive() {
        return;
    }
    let ppp = ui.ctx().pixels_per_point().max(1.0);
    let radius = radius
        .min(rect.width() * 0.5)
        .min(rect.height() * 0.5)
        .max(0.0);
    let half = rect.size() * 0.5;
    let bounds = rect.expand(1.0 / ppp);
    let step = 1.0 / ppp;
    let nx = (bounds.width() / step).ceil().max(1.0) as u32;
    let ny = (bounds.height() / step).ceil().max(1.0) as u32;
    let mut mesh = egui::Mesh::default();
    for y in 0..=ny {
        for x in 0..=nx {
            let pos = bounds.min
                + Vec2::new(
                    bounds.width() * x as f32 / nx as f32,
                    bounds.height() * y as f32 / ny as f32,
                );
            let q = (pos - rect.center()).abs() - (half - Vec2::splat(radius));
            let outside = Vec2::new(q.x.max(0.0), q.y.max(0.0)).length();
            let sdf = outside + q.x.max(q.y).min(0.0) - radius;
            let coverage = (0.5 - sdf * ppp).clamp(0.0, 1.0);
            let alpha = (opacity(pos) * coverage).clamp(0.0, 255.0) as u8;
            mesh.colored_vertex(
                pos,
                Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], alpha),
            );
            if x > 0 && y > 0 {
                let i = y * (nx + 1) + x;
                mesh.add_triangle(i, i - 1, i - (nx + 1));
                mesh.add_triangle(i - 1, i - (nx + 2), i - (nx + 1));
            }
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

fn hover_light(ui: &egui::Ui, rect: egui::Rect, amount: f32, radius: f32) {
    if amount <= 0.0 {
        return;
    }
    let p = ui.input(|i| i.pointer.hover_pos()).unwrap_or(rect.center());
    rounded_effect(ui, rect, radius, [61, 95, 181], |pos| {
        95.0 * amount.clamp(0.0, 1.0) * (1.0 - pos.distance(p) / 77.0).clamp(0.0, 1.0).powi(2)
    });
}

// Layer soft rounded silhouettes from the outside inward to approximate a blurred shadow.
fn button_shadow(ui: &egui::Ui, rect: egui::Rect, amount: f32) {
    let amount = amount.clamp(0.0, 1.0);
    if amount <= 0.0 {
        return;
    }
    let painter = ui.painter().with_clip_rect(ui.ctx().screen_rect());
    let base = rect.translate(Vec2::new(0.0, 5.0 * amount));
    let radius = (rect.height() * 0.5).min(18.0);
    for n in (0..=14).rev() {
        let t = n as f32 / 14.0;
        let spread = (1.0 + 10.0 * t) * amount;
        let alpha = (10.0 * amount * (1.0 - t * 0.88)) as u8;
        painter.rect_filled(
            base.expand(spread),
            (radius + spread).round() as u8,
            Color32::from_black_alpha(alpha),
        );
    }
}
fn save_sweep(ui: &egui::Ui, response: &egui::Response, rect: egui::Rect) {
    if reduced_motion() {
        return;
    }
    let now = ui.input(|i| i.time);
    let key = response.id.with("sweep-start");
    let start = ui.ctx().data_mut(|d| {
        let previous = d.get_temp::<(bool, f64)>(key).unwrap_or((false, now));
        let next = if response.hovered() && !previous.0 {
            (true, now)
        } else {
            (response.hovered(), previous.1)
        };
        d.insert_temp(key, next);
        next.1
    });
    let t = ((now - start) / 1.0).clamp(0.0, 1.0) as f32;
    if !response.hovered() || t >= 1.0 {
        return;
    }
    let progress = bezier(t, 0.4, 0.0, 0.2, 1.0);
    let center = rect.left() - rect.width() * 0.4 + rect.width() * 1.8 * progress;
    let alpha = (t / 0.18).min((1.0 - t) / 0.18).clamp(0.0, 1.0);
    rounded_effect(ui, rect, 18.0, [255, 255, 255], |pos| {
        let skewed_x = pos.x + (pos.y - rect.center().y) * 0.36;
        let band = (1.0 - (skewed_x - center).abs() / (rect.width() * 0.2)).clamp(0.0, 1.0);
        140.0 * alpha * band * band
    });
    ui.ctx().request_repaint();
}

pub(super) fn intro(ui: &mut egui::Ui, id: &'static str, delay: f64, duration: f64) -> f32 {
    if reduced_motion() {
        return 1.0;
    }
    let key = egui::Id::new(id);
    let now = ui.input(|i| i.time);
    let start = ui.ctx().data_mut(|d| {
        if let Some(start) = d.get_temp::<f64>(key) {
            start
        } else {
            d.insert_temp(key, now);
            now
        }
    });
    let t = ((now - start - delay) / duration).clamp(0.0, 1.0) as f32;
    let eased = ease_out(t);
    ui.set_opacity(eased);
    if t < 1.0 {
        ui.ctx().request_repaint();
    }
    eased
}

pub(super) fn logo_label(ui: &mut egui::Ui) {
    let key = egui::Id::new("logo-hover");
    let was_hovered = ui.ctx().data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
    let hover = motion(ui, key, was_hovered, 0.5, true);
    let response = tracked_label(
        ui,
        "T&M",
        crate::markdown::display_font(24.0),
        accent(),
        0.5 + 3.5 * hover,
    );
    if response.hovered() != was_hovered {
        ui.ctx()
            .data_mut(|d| d.insert_temp(key, response.hovered()));
        ui.ctx().request_repaint();
    }
    if hover > 0.0 {
        ui.painter().rect_filled(
            response.rect.expand(2.0),
            8,
            Color32::from_rgba_unmultiplied(61, 95, 181, (12.0 * hover.min(1.0)) as u8),
        );
    }
}

pub(super) fn tracked_label(
    ui: &mut egui::Ui,
    text: &str,
    font: FontId,
    color: Color32,
    spacing: f32,
) -> egui::Response {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::text::TextFormat {
            font_id: font,
            color,
            extra_letter_spacing: spacing,
            ..Default::default()
        },
    );
    ui.label(job)
}

pub(super) fn cap_label(ui: &mut egui::Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        let id = ui.make_persistent_id(("caption", text));
        let was_hovered = ui.ctx().data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
        let hover = motion(ui, id, was_hovered, 0.4, false);
        let response = tracked_label(
            ui,
            &text.to_uppercase(),
            crate::markdown::ui_semibold(10.5),
            blend(muted(), accent(), hover.clamp(0.0, 1.0)),
            1.2 + 1.2 * hover,
        );
        if response.hovered() != was_hovered {
            ui.ctx().data_mut(|d| d.insert_temp(id, response.hovered()));
            ui.ctx().request_repaint();
        }
    });
}

pub(super) fn separator_line(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    for i in 0..24 {
        let t = (i as f32 + 0.5) / 24.0;
        let c = blend(canvas(), border(), (t * std::f32::consts::PI).sin());
        ui.painter().line_segment(
            [
                egui::pos2(
                    rect.left() + rect.width() * i as f32 / 24.0,
                    rect.center().y,
                ),
                egui::pos2(
                    rect.left() + rect.width() * (i + 1) as f32 / 24.0,
                    rect.center().y,
                ),
            ],
            Stroke::new(1.0_f32, c),
        );
    }
}

fn button_ripple(ui: &egui::Ui, response: &egui::Response, rect: egui::Rect, radius: f32) {
    if reduced_motion() {
        return;
    }
    let id = response.id.with("ripple");
    let now = ui.input(|i| i.time);
    if response.hovered() && ui.input(|i| i.pointer.any_pressed()) {
        let position = ui
            .input(|i| i.pointer.interact_pos())
            .unwrap_or(rect.center());
        ui.ctx().data_mut(|d| d.insert_temp(id, (now, position)));
    }
    if let Some((start, pos)) = ui.ctx().data(|d| d.get_temp::<(f64, egui::Pos2)>(id)) {
        let t = ((now - start) / 0.7).clamp(0.0, 1.0) as f32;
        if t < 1.0 {
            let k = ease_out(t);
            let radius_px = (130.0 * k).max(0.1);
            rounded_effect(ui, rect, radius, [215, 228, 255], |point| {
                let falloff = (1.0 - point.distance(pos) / (radius_px * 0.65)).clamp(0.0, 1.0);
                75.0 * (1.0 - k) * falloff
            });
            ui.ctx().request_repaint();
        }
    }
}
pub(super) fn chip_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let font = crate::markdown::ui_font(12.5);
    let width = ui.fonts(|f| {
        f.layout_no_wrap(label.to_owned(), font.clone(), ink())
            .size()
            .x
    }) + 24.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 27.0), Sense::click());
    link_cursor(ui, &response);
    let hover = motion(ui, response.id, response.hovered(), 0.6, true);
    let press = motion(
        ui,
        response.id.with("press"),
        response.is_pointer_button_down_on(),
        0.3,
        true,
    );
    let painted = egui::Rect::from_center_size(
        rect.center() + Vec2::new(0.0, -3.0 * hover),
        rect.size() * (1.0 + 0.08 * hover - 0.14 * press),
    );
    button_shadow(ui, painted, hover * 0.8);
    ui.painter()
        .rect_filled(painted, 9, blend(soft(), pill(), hover.clamp(0.0, 1.0)));
    hover_light(ui, painted, hover, 9.0);
    let mut font = font;
    font.size *= 1.0 + 0.08 * hover - 0.14 * press;
    ui.painter().text(
        painted.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font,
        blend(ink(), accent(), hover.clamp(0.0, 1.0)),
    );
    button_ripple(ui, &response, painted, 9.0);
    response
}
pub(super) fn toolbar_button(ui: &mut egui::Ui, glyph: Icon, label: &str, primary: bool) -> bool {
    if ui.ctx().screen_rect().width() > COMPACT_WIDTH {
        return action_button(ui, glyph, label, primary);
    }
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    link_cursor(ui, &response);
    let hover = motion(ui, response.id, response.hovered(), 0.6, true);
    let painted = egui::Rect::from_center_size(
        rect.center() + Vec2::new(0.0, -3.0 * hover),
        rect.size() * (1.0 + 0.07 * hover),
    );
    button_shadow(ui, painted, hover);
    if primary || hover > 0.0 {
        ui.painter()
            .rect_filled(painted, 17, if primary { accent() } else { soft() });
    }
    if primary {
        save_sweep(ui, &response, painted);
    } else {
        hover_light(ui, painted, hover, 17.0);
    }
    let angle = icon_angle(glyph, hover);
    paint_icon_transformed(
        ui,
        glyph,
        painted.center() - Vec2::splat(7.0),
        if primary {
            Color32::from_rgb(242, 246, 255)
        } else {
            blend(ink(), accent(), hover.clamp(0.0, 1.0))
        },
        1.0 + 0.3 * hover,
        angle,
    );
    button_ripple(ui, &response, painted, 17.0);
    let clicked = response.clicked();
    response.on_hover_text(label);
    clicked
}
fn icon_angle(glyph: Icon, hover: f32) -> f32 {
    match glyph {
        Icon::Plus => std::f32::consts::PI * hover,
        Icon::Settings => std::f32::consts::FRAC_PI_2 * hover,
        _ => 22.0_f32.to_radians() * hover,
    }
}
pub(super) fn action_button(ui: &mut egui::Ui, glyph: Icon, label: &str, primary: bool) -> bool {
    let font = crate::markdown::ui_medium(13.5);
    let width = ui.fonts(|f| {
        f.layout_no_wrap(label.to_owned(), font.clone(), ink())
            .size()
            .x
    }) + 51.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::click());
    link_cursor(ui, &response);
    let hover = motion(ui, response.id, response.hovered(), 0.6, true);
    let press = motion(
        ui,
        response.id.with("press"),
        response.is_pointer_button_down_on(),
        0.3,
        true,
    );
    let scale = 1.0 + 0.07 * hover - 0.13 * press;
    let painted = egui::Rect::from_center_size(
        rect.center() + Vec2::new(0.0, -3.0 * hover),
        rect.size() * scale,
    );
    button_shadow(ui, painted, hover);
    let fill = if primary {
        accent()
    } else {
        blend(Color32::TRANSPARENT, soft(), hover.clamp(0.0, 1.0))
    };
    ui.painter().rect_filled(painted, 18, fill);
    if primary {
        save_sweep(ui, &response, painted);
    } else {
        hover_light(ui, painted, hover, 18.0);
    }
    let color = if primary {
        Color32::from_rgb(242, 246, 255)
    } else {
        blend(ink(), accent(), hover.clamp(0.0, 1.0))
    };
    let center = painted.left_center() + Vec2::new(17.0 * scale, -hover);
    paint_icon_transformed(
        ui,
        glyph,
        center - Vec2::splat(7.0),
        color,
        1.0 + 0.3 * hover,
        icon_angle(glyph, hover),
    );
    let mut font = font;
    font.size *= scale;
    ui.painter().text(
        painted.left_center() + Vec2::new(33.0 * scale, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        color,
    );
    button_ripple(ui, &response, painted, 18.0);
    response.clicked()
}
fn gradient_row(ui: &egui::Ui, rect: egui::Rect, amount: f32) {
    let mut mesh = egui::Mesh::default();
    let left = blend(canvas(), accent(), 0.24 * amount);
    let right = blend(canvas(), accent(), 0.04 * amount);
    mesh.colored_vertex(rect.center(), blend(left, right, 0.5));
    let radius = 10.0_f32.min(rect.height() * 0.5);
    let corners = [
        (
            egui::pos2(rect.left() + radius, rect.top() + radius),
            std::f32::consts::PI,
        ),
        (
            egui::pos2(rect.right() - radius, rect.top() + radius),
            1.5 * std::f32::consts::PI,
        ),
        (
            egui::pos2(rect.right() - radius, rect.bottom() - radius),
            0.0,
        ),
        (
            egui::pos2(rect.left() + radius, rect.bottom() - radius),
            0.5 * std::f32::consts::PI,
        ),
    ];
    for (center, start) in corners {
        for step in 0..=5 {
            let angle = start + step as f32 * std::f32::consts::FRAC_PI_2 / 5.0;
            let p = center + Vec2::angled(angle) * radius;
            let t = ((p.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            mesh.colored_vertex(p, blend(left, right, t));
        }
    }
    let count = mesh.vertices.len() as u32;
    for i in 1..count {
        mesh.add_triangle(0, i, if i + 1 == count { 1 } else { i + 1 });
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

fn tree_note_button(
    ui: &mut egui::Ui,
    title: &str,
    selected: bool,
    id: egui::Id,
    row_index: usize,
) -> egui::Response {
    let enter = if reduced_motion() {
        1.0
    } else {
        let now = ui.input(|i| i.time);
        let start = ui
            .ctx()
            .data(|d| d.get_temp::<f64>(egui::Id::new("sidebar-intro")))
            .unwrap_or(now);
        let t = ((now - start - 0.1 - row_index as f64 * 0.06) / 0.55).clamp(0.0, 1.0) as f32;
        if t < 1.0 {
            ui.ctx().request_repaint();
        }
        ease_out(t)
    };
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 34.0),
        Sense::click_and_drag(),
    );
    link_cursor(ui, &response);
    let hover = motion(ui, id, response.hovered(), 0.6, true);
    let active = motion(ui, id.with("active"), selected, 0.3, false);
    let press = motion(
        ui,
        id.with("press"),
        response.is_pointer_button_down_on(),
        0.3,
        true,
    );
    let painted = egui::Rect::from_center_size(
        rect.center() + Vec2::new(7.0 * hover - 22.0 * (1.0 - enter), 0.0),
        rect.size() * (1.0 - 0.05 * press),
    );
    if active > 0.0 {
        gradient_row(ui, painted, active * enter);
    } else if hover > 0.0 {
        ui.painter()
            .rect_filled(painted, 10, soft().gamma_multiply(hover.clamp(0.0, 1.0)));
    }
    hover_light(ui, painted, hover, 10.0);
    let painter = ui.painter().with_clip_rect(rect.union(painted));
    painter.text(
        painted.left_center() + Vec2::new(12.0 + 4.0 * hover, 0.0),
        egui::Align2::LEFT_CENTER,
        title,
        crate::markdown::ui_font(13.5),
        if selected { Color32::WHITE } else { ink() }.gamma_multiply(enter),
    );
    if active > 0.0 || hover > 0.0 {
        let time = ui.input(|i| i.time) as f32;
        let pulse = if selected && reduced_motion() {
            1.0
        } else if selected {
            0.775 + 0.225 * (time * std::f32::consts::TAU / 2.4).cos()
        } else {
            hover * 0.7
        };
        painter.circle_filled(
            painted.right_center() - Vec2::new(13.0, 0.0),
            3.0 * pulse,
            accent().gamma_multiply(enter),
        );
        if selected && !reduced_motion() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(16));
        }
    }
    response
}

pub(super) fn paint_icon_transformed(
    ui: &egui::Ui,
    glyph: Icon,
    origin: egui::Pos2,
    color: Color32,
    scale: f32,
    angle: f32,
) {
    let painter = ui.painter();
    let stroke = Stroke::new(1.2_f32 * scale, color);
    let (sin, cos) = angle.sin_cos();
    let point = |v: Vec2| {
        let p = (v - Vec2::splat(7.0)) * scale;
        origin + Vec2::splat(7.0) + Vec2::new(p.x * cos - p.y * sin, p.x * sin + p.y * cos)
    };
    let line = |from: [f32; 2], to: [f32; 2]| {
        painter.line_segment(
            [
                point(Vec2::new(from[0], from[1])),
                point(Vec2::new(to[0], to[1])),
            ],
            stroke,
        );
    };
    match glyph {
        Icon::Plus => {
            line([7.0, 1.0], [7.0, 13.0]);
            line([1.0, 7.0], [13.0, 7.0]);
        }
        Icon::Folder => {
            line([1.0, 4.0], [6.0, 4.0]);
            line([6.0, 4.0], [8.0, 6.0]);
            line([8.0, 6.0], [14.0, 6.0]);
            line([14.0, 6.0], [13.0, 12.0]);
            line([13.0, 12.0], [1.0, 12.0]);
            line([1.0, 12.0], [1.0, 4.0]);
        }
        Icon::Open => {
            line([2.0, 7.0], [12.0, 7.0]);
            line([8.0, 3.0], [12.0, 7.0]);
            line([8.0, 11.0], [12.0, 7.0]);
        }
        Icon::Save => {
            line([2.0, 1.0], [11.0, 1.0]);
            line([11.0, 1.0], [13.0, 3.0]);
            line([13.0, 3.0], [13.0, 13.0]);
            line([13.0, 13.0], [1.0, 13.0]);
            line([1.0, 13.0], [1.0, 1.0]);
            line([4.0, 1.0], [4.0, 5.0]);
            line([4.0, 5.0], [10.0, 5.0]);
            line([10.0, 5.0], [10.0, 1.0]);
            line([4.0, 13.0], [4.0, 8.0]);
            line([4.0, 8.0], [10.0, 8.0]);
            line([10.0, 8.0], [10.0, 13.0]);
        }
        Icon::Search => {
            painter.circle_stroke(point(Vec2::new(6.0, 6.0)), 4.2 * scale, stroke);
            line([9.0, 9.0], [14.0, 14.0]);
        }
        Icon::Note => {
            line([2.0, 1.0], [10.0, 1.0]);
            line([10.0, 1.0], [13.0, 4.0]);
            line([13.0, 4.0], [13.0, 13.0]);
            line([13.0, 13.0], [2.0, 13.0]);
            line([2.0, 13.0], [2.0, 1.0]);
            line([4.0, 7.0], [10.0, 7.0]);
            line([4.0, 10.0], [10.0, 10.0]);
        }
        Icon::Settings => {
            let center = point(Vec2::splat(7.0));
            let mut points = Vec::with_capacity(32);
            for tooth in 0..8 {
                for (offset, radius) in [(0.0_f32, 5.2_f32), (0.22, 7.0), (0.55, 7.0), (0.78, 5.2)]
                {
                    let angle = (tooth as f32 + offset) * std::f32::consts::TAU / 8.0;
                    points.push(point(Vec2::splat(7.0) + Vec2::angled(angle) * radius));
                }
            }
            for i in 0..points.len() {
                painter.line_segment(
                    [points[i], points[(i + 1) % points.len()]],
                    Stroke::new(1.2 * scale, color),
                );
            }
            painter.circle_stroke(center, 2.25 * scale, Stroke::new(1.35_f32, color));
        }
        Icon::Trash => {
            line([2.0, 4.0], [13.0, 4.0]);
            line([5.0, 2.0], [10.0, 2.0]);
            line([4.0, 5.0], [5.0, 13.0]);
            line([5.0, 13.0], [11.0, 13.0]);
            line([11.0, 13.0], [12.0, 5.0]);
            line([7.0, 6.0], [7.0, 11.0]);
        }
        Icon::Close => {
            line([2.0, 2.0], [12.0, 12.0]);
            line([12.0, 2.0], [2.0, 12.0]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_reaches_endpoints() {
        for curve in [spring as fn(f32) -> f32, ease_out] {
            assert!(curve(0.0).abs() < 0.001);
            assert!((curve(1.0) - 1.0).abs() < 0.001);
        }
    }
}
