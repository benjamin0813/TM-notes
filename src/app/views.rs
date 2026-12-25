use super::widgets::*;
use super::*;

const FONT_LICENSES: [(&str, &str); 4] = [
    ("EB Garamond", include_str!("../../assets/fonts/EB-OFL.txt")),
    (
        "IM Fell English",
        include_str!("../../assets/fonts/Fell-OFL.txt"),
    ),
    (
        "Hanken Grotesk",
        include_str!("../../assets/fonts/Hanken-OFL.txt"),
    ),
    (
        "Space Grotesk",
        include_str!("../../assets/fonts/Space-OFL.txt"),
    ),
];

impl NotesApp {
    pub(super) fn show_toolbar(&mut self, ctx: &egui::Context) {
        let mut action = None;
        egui::TopBottomPanel::top("toolbar")
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(canvas())
                    .inner_margin(egui::Margin {
                        left: 22,
                        right: 18,
                        top: 0,
                        bottom: 0,
                    }),
            )
            .show(ctx, |ui| {
                intro(ui, "header-intro", 0.0, 0.7);
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), HEADER_HEIGHT),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        logo_label(ui);
                        tracked_label(ui, "NOTES", crate::markdown::ui_semibold(11.0), ink(), 1.5);
                        if ui.ctx().screen_rect().width() <= COMPACT_WIDTH
                            && toolbar_button(ui, Icon::Note, "Biblioteca", false)
                        {
                            action = Some(5);
                        }
                        if ui.ctx().screen_rect().width() > 950.0 {
                            ui.add_space(6.0);
                            let (dot, _) = ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
                            let pulse = if self.dirty && !reduced_motion() {
                                0.55 + 0.45 * (ui.input(|i| i.time) as f32 * 4.8).sin()
                            } else {
                                1.0
                            };
                            ui.painter().circle_filled(
                                dot.center(),
                                3.0,
                                if self.dirty {
                                    accent().gamma_multiply(pulse)
                                } else {
                                    muted()
                                },
                            );
                            ui.label(
                                RichText::new(if self.dirty {
                                    "Cuaderno sin guardar"
                                } else {
                                    self.current_path
                                        .as_deref()
                                        .map(|_| "Cuaderno guardado")
                                        .unwrap_or("Cuaderno sin guardar")
                                })
                                .font(crate::markdown::ui_font(12.0))
                                .color(muted()),
                            );
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if toolbar_button(ui, Icon::Settings, "Ajustes", false) {
                                action = Some(4);
                            }
                            if toolbar_button(ui, Icon::Save, "Guardar", true) {
                                action = Some(0);
                            }
                            if toolbar_button(ui, Icon::Open, "Abrir", false) {
                                action = Some(1);
                            }
                            if toolbar_button(ui, Icon::Folder, "Carpeta", false) {
                                action = Some(2);
                            }
                            if toolbar_button(ui, Icon::Plus, "Nueva nota", false) {
                                action = Some(3);
                            }
                        });
                    },
                );
            });
        match action {
            Some(0) => self.save(),
            Some(1) => self.request_open(),
            Some(2) => self.new_folder(),
            Some(3) => self.new_note(),
            Some(4) => self.settings_open = true,
            Some(5) => self.compact_library = !self.compact_library,
            _ => {}
        }
        if self.dirty && !reduced_motion() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
    }
    pub(super) fn show_sidebar(&mut self, ctx: &egui::Context) {
        if ctx.screen_rect().width() <= COMPACT_WIDTH && !self.compact_library {
            self.hover_target = None;
            return;
        }
        let mut action = None;
        let mut target = None;
        let mut link_action = None;
        let dragging = self.dragging.is_some();
        egui::SidePanel::left("sidebar")
            .exact_width(SIDEBAR_WIDTH)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(sidebar())
                    .inner_margin(egui::Margin {
                        left: 14,
                        right: 14,
                        top: 0,
                        bottom: 32,
                    }),
            )
            .show(ctx, |ui| {
                intro(ui, "sidebar-intro", 0.1, 0.8);
                ui.add_space(42.0);
                cap_label(ui, "Biblioteca");
                let search_bg = ui.painter().add(egui::Shape::Noop);
                let search_frame = egui::Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .corner_radius(12)
                    .inner_margin(egui::Margin::symmetric(12, 0))
                    .show(ui, |ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(ui.available_width(), 34.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                let (icon_rect, _) =
                                    ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                                let response = ui.add(
                                    egui::TextEdit::singleline(&mut self.search_query)
                                        .font(crate::markdown::ui_font(13.5))
                                        .hint_text("Buscar notas")
                                        .margin(egui::Margin::ZERO)
                                        .frame(false)
                                        .desired_width(ui.available_width()),
                                );
                                let focus = motion(
                                    ui,
                                    response.id.with("search-focus"),
                                    response.has_focus(),
                                    0.65,
                                    true,
                                );
                                paint_icon_transformed(
                                    ui,
                                    Icon::Search,
                                    icon_rect.left_top() + Vec2::splat(2.0),
                                    blend(muted(), accent(), focus.clamp(0.0, 1.0)),
                                    1.0 + 0.25 * focus,
                                    -12.0_f32.to_radians() * focus,
                                );
                                response
                            },
                        )
                        .inner
                    });
                let search = search_frame.inner;
                let focus = motion(
                    ui,
                    search.id.with("search-background"),
                    search.has_focus(),
                    0.65,
                    true,
                );
                let hover = motion(
                    ui,
                    search.id.with("search-hover"),
                    ui.rect_contains_pointer(search_frame.response.rect),
                    0.65,
                    true,
                );
                let rect = egui::Rect::from_center_size(
                    search_frame.response.rect.center(),
                    search_frame.response.rect.size() * (1.0 + 0.04 * focus),
                );
                if focus > 0.0 {
                    ui.painter().rect_filled(
                        rect.expand(4.0 * focus),
                        14,
                        Color32::from_rgba_unmultiplied(61, 95, 181, (30.0 * focus.min(1.0)) as u8),
                    );
                }
                ui.painter().set(
                    search_bg,
                    egui::Shape::rect_filled(
                        rect,
                        12,
                        blend(
                            soft(),
                            if focus > 0.0 { canvas() } else { pill() },
                            focus.max(hover * 0.5).clamp(0.0, 1.0),
                        ),
                    ),
                );
                ui.add_space(9.0);
                let height = (ui.available_height() - 32.0).max(40.0);
                ui.allocate_ui(Vec2::new(ui.available_width(), height), |ui| {
                    egui::ScrollArea::vertical()
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            cap_label(ui, "Cuaderno actual");
                            let root = ui
                                .allocate_ui_with_layout(
                                    Vec2::new(ui.available_width(), 20.0),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        ui.add_space(8.0);
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new("Raíz del cuaderno")
                                                    .font(crate::markdown::ui_medium(14.0))
                                                    .color(accent()),
                                            )
                                            .sense(Sense::click()),
                                        )
                                    },
                                )
                                .inner;
                            drop_zone(
                                ui,
                                &root,
                                &mut target,
                                DropTarget {
                                    folder: None,
                                    linked: false,
                                },
                                dragging,
                            );
                            link_cursor(ui, &root);
                            if root.clicked() {
                                action = Some(TreeAction::Root);
                            }
                            render_tree(
                                ui,
                                TreeOptions {
                                    workspace: &self.workspace,
                                    selected_note: self.selected_note.as_deref(),
                                    linked: false,
                                    dragging,
                                },
                                &self.search_query,
                                &mut action,
                                &mut target,
                            );
                            let query = self.search_query.trim().to_lowercase();
                            if !query.is_empty()
                                && !self.workspace.notes.iter().any(|n| {
                                    n.title.to_lowercase().contains(&query)
                                        || n.body.to_lowercase().contains(&query)
                                })
                                && !self
                                    .workspace
                                    .folders
                                    .iter()
                                    .any(|f| f.name.to_lowercase().contains(&query))
                            {
                                ui.label(RichText::new("Sin resultados").color(muted()));
                            }
                            ui.add_space(10.0);
                            separator_line(ui);
                            ui.add_space(5.0);
                            ui.horizontal_wrapped(|ui| {
                                if chip_button(ui, "Vincular…").clicked() {
                                    link_action = Some(false);
                                }
                                if chip_button(ui, "Nuevo destino…").clicked() {
                                    link_action = Some(true);
                                }
                            });
                            if let Some(linked) = self.linked.as_ref() {
                                ui.add_space(12.0);
                                ui.push_id("linked-notebook", |ui| {
                                    cap_label(ui, file_name(&linked.path));
                                    ui.horizontal(|ui| {
                                        if chip_button(ui, "+ Carpeta").clicked() {
                                            action = Some(TreeAction::LinkedFolder(None));
                                        }
                                    });
                                    let root = ui.add_sized(
                                        [ui.available_width(), 28.0],
                                        egui::Label::new(
                                            RichText::new("Raíz del destino").color(accent()),
                                        )
                                        .sense(Sense::hover()),
                                    );
                                    drop_zone(
                                        ui,
                                        &root,
                                        &mut target,
                                        DropTarget {
                                            folder: None,
                                            linked: true,
                                        },
                                        dragging,
                                    );
                                    render_tree(
                                        ui,
                                        TreeOptions {
                                            workspace: &linked.workspace,
                                            selected_note: None,
                                            linked: true,
                                            dragging,
                                        },
                                        "",
                                        &mut action,
                                        &mut target,
                                    );
                                });
                            }
                            ui.add_space(8.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new("Arrastra documentos a una carpeta o cuaderno.")
                                        .font(crate::markdown::ui_font(11.5))
                                        .color(muted()),
                                )
                                .wrap(),
                            );
                        });
                });
                if self.selected_note.is_none() {
                    if let Some(id) = self.selected_folder.as_deref() {
                        if let Some(folder) = self.workspace.folder_mut(id) {
                            ui.label(
                                RichText::new("Carpeta seleccionada")
                                    .font(crate::markdown::ui_font(11.5))
                                    .color(muted()),
                            );
                            if ui.text_edit_singleline(&mut folder.name).changed() {
                                self.dirty = true;
                            }
                        }
                    }
                }
                ui.add_space(4.0);
                ui.add(egui::Label::new(
                    RichText::new(if self.dirty {
                        "Sin guardar"
                    } else {
                        "Todo guardado"
                    })
                    .font(crate::markdown::ui_medium(11.5))
                    .color(if self.dirty { accent() } else { muted() }),
                ))
                .on_hover_text(&self.status);
            });
        self.hover_target = target;
        match action {
            Some(TreeAction::Select(Item::Note(id))) => self.select_note(id),
            Some(TreeAction::Select(Item::Folder(id))) => {
                self.selected_folder = Some(id);
                self.selected_note = None;
            }
            Some(TreeAction::Root) => {
                self.selected_folder = None;
                self.selected_note = None;
            }
            Some(TreeAction::Delete(item)) => self.delete_item = Some(item),
            Some(TreeAction::NewNote(id)) => {
                self.selected_folder = Some(id);
                self.new_note();
            }
            Some(TreeAction::NewFolder(id)) => {
                self.selected_folder = Some(id);
                self.new_folder();
            }
            Some(TreeAction::StartDrag(note)) => {
                self.dragging = Some(note);
            }
            Some(TreeAction::LinkedFolder(parent)) => {
                self.linked_folder_parent = Some(parent);
                self.linked_folder_name = "Carpeta nueva".into();
            }
            None => {}
        }
        if let Some(create) = link_action {
            self.link_notebook(create);
        }
    }
    pub(super) fn show_editor(&mut self, ctx: &egui::Context) {
        let margin = if ctx.screen_rect().width() <= COMPACT_WIDTH {
            egui::Margin::same(22)
        } else {
            egui::Margin {
                left: 56,
                right: 40,
                top: 58,
                bottom: 40,
            }
        };
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(canvas()).inner_margin(margin))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let rise = intro(ui, "editor-intro", 0.15, 0.9);
                        ui.add_space((1.0 - rise) * 22.0);
                        let selected = self.selected_note.clone();
                        let editable_title = self
                            .current_path
                            .as_deref()
                            .is_none_or(|p| is_mdfz(p) || is_mdiz(p));
                        let mut changed = false;
                        if let Some(id) = selected.as_deref() {
                            if let Some(note) = self.workspace.note_mut(id) {
                                ui.horizontal(|ui| {
                                    tracked_label(
                                        ui,
                                        "DOCUMENTO",
                                        crate::markdown::ui_medium(11.5),
                                        accent(),
                                        1.0,
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let words = crate::markdown::word_count(&note.body);
                                        let now = ui.input(|i| i.time);
                                        let key = egui::Id::new("word-count-bump");
                                        let changed_at = ui.ctx().data_mut(|d| {
                                            let (previous, at) = d
                                                .get_temp::<(usize, f64)>(key)
                                                .unwrap_or((words, now));
                                            let at = if previous != words { now } else { at };
                                            d.insert_temp(key, (words, at));
                                            at
                                        });
                                        let t = ((now - changed_at) / 0.4).clamp(0.0, 1.0) as f32;
                                        if t < 1.0 && !reduced_motion() {
                                            ui.ctx().request_repaint();
                                        }
                                        let color = if t < 1.0 && !reduced_motion() {
                                            accent()
                                        } else {
                                            muted()
                                        };
                                        let text = if words == 1 {
                                            "1 palabra".to_owned()
                                        } else {
                                            format!("{words} palabras")
                                        };
                                        let galley = ui.painter().layout_no_wrap(
                                            text,
                                            crate::markdown::ui_font(12.0),
                                            color,
                                        );
                                        let (rect, _) =
                                            ui.allocate_exact_size(galley.size(), Sense::hover());
                                        let bump = if reduced_motion() {
                                            0.0
                                        } else {
                                            (t * std::f32::consts::PI).sin() * 5.0
                                        };
                                        ui.painter().galley(
                                            rect.min - Vec2::new(0.0, bump),
                                            galley,
                                            color,
                                        );
                                    });
                                });
                                ui.add_space(16.0);
                                let title_hover = motion(
                                    ui,
                                    egui::Id::new(("title-hover", id)),
                                    self.title_hover,
                                    0.6,
                                    false,
                                );
                                if editable_title {
                                    let mut title_layout =
                                        |ui: &egui::Ui, text: &str, width: f32| {
                                            let mut job = egui::text::LayoutJob::default();
                                            job.wrap.max_width = width;
                                            job.append(
                                                text,
                                                0.0,
                                                egui::text::TextFormat {
                                                    font_id: crate::markdown::display_font(44.0),
                                                    color: ink(),
                                                    extra_letter_spacing: -0.3 + 1.5 * title_hover,
                                                    ..Default::default()
                                                },
                                            );
                                            ui.fonts(|fonts| fonts.layout_job(job))
                                        };
                                    let title = ui.add(
                                        egui::TextEdit::singleline(&mut note.title)
                                            .font(crate::markdown::display_font(44.0))
                                            .text_color(ink())
                                            .hint_text("Sin título")
                                            .desired_width(f32::INFINITY)
                                            .margin(egui::Margin::ZERO)
                                            .frame(false)
                                            .layouter(&mut title_layout),
                                    );
                                    self.title_hover = title.hovered() || title.has_focus();
                                    changed |= title.changed();
                                } else {
                                    ui.label(
                                        RichText::new(&note.title)
                                            .font(crate::markdown::display_font(44.0))
                                            .color(ink()),
                                    );
                                }
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    if chip_button(ui, "Adjuntar imagen…").clicked() {
                                        if let Some(path) = rfd::FileDialog::new()
                                            .add_filter(
                                                "Imágenes PNG y JPEG",
                                                &["png", "jpg", "jpeg"],
                                            )
                                            .pick_file()
                                        {
                                            match crate::document::attach_image(note, &path) {
                                                Ok(()) => changed = true,
                                                Err(error) => self.error = Some(error),
                                            }
                                        }
                                    }
                                    if chip_button(ui, "Exportar .mdiz…").clicked() {
                                        if let Some(path) = rfd::FileDialog::new()
                                            .set_title("Exportar Markdown con imágenes")
                                            .add_filter("Markdown con imágenes", &["mdiz"])
                                            .set_file_name("Documento.mdiz")
                                            .save_file()
                                        {
                                            let path = with_default_extension(path, "mdiz");
                                            if !is_mdiz(&path) {
                                                self.error = Some("Elige un archivo .mdiz.".into());
                                            } else {
                                                match crate::document::save(&path, note) {
                                                    Ok(()) => {
                                                        self.status = format!(
                                                            "Exportado: {}",
                                                            file_name(&path)
                                                        )
                                                    }
                                                    Err(error) => self.error = Some(error),
                                                }
                                            }
                                        }
                                    }
                                });
                                ui.add_space(19.0);
                                let cursor_char = self.cursor_char;
                                let mut layouter = |ui: &egui::Ui, text: &str, width: f32| {
                                    let job = crate::markdown::layout(text, width, cursor_char);
                                    ui.fonts(|fonts| fonts.layout_job(job))
                                };
                                let code_layer = ui.painter().add(egui::Shape::Noop);
                                let output = ui
                                    .scope(|ui| {
                                        ui.visuals_mut().text_cursor.stroke = Stroke::NONE;
                                        egui::TextEdit::multiline(&mut note.body)
                                            .id_salt(("paper-editor", id))
                                            .font(crate::markdown::body_font(22.0))
                                            .text_color(ink())
                                            .hint_text("Empieza a escribir…")
                                            .desired_width(f32::INFINITY)
                                            .margin(egui::Margin::ZERO)
                                            .desired_rows(8)
                                            .frame(false)
                                            .layouter(&mut layouter)
                                            .show(ui)
                                    })
                                    .inner;
                                ui.painter().set(
                                    code_layer,
                                    egui::Shape::Vec(crate::markdown::code_shapes(
                                        &output.galley,
                                        output.galley_pos,
                                        output.text_clip_rect,
                                        output.response.rect.width(),
                                        ui.input(|i| i.pointer.hover_pos()),
                                        ui,
                                        output.response.id,
                                    )),
                                );
                                let code_cursor = if output.response.has_focus() {
                                    output
                                        .cursor_range
                                        .map_or(usize::MAX, |range| range.primary.ccursor.index)
                                } else {
                                    usize::MAX
                                };
                                crate::markdown::code_controls(
                                    ui,
                                    &output.galley,
                                    output.galley_pos,
                                    output.text_clip_rect,
                                    output.response.rect.width(),
                                    output.response.id,
                                    code_cursor,
                                );
                                crate::markdown::link_controls(
                                    ui,
                                    &output.galley,
                                    output.galley_pos,
                                    output.text_clip_rect,
                                    output.response.id,
                                );
                                if !output.response.changed() {
                                    if let Some(index) = crate::markdown::document_controls(
                                        ui,
                                        &output.galley,
                                        output.galley_pos,
                                        output.text_clip_rect,
                                        output.response.id,
                                        code_cursor,
                                    ) {
                                        if let Some((byte, ch)) =
                                            note.body.char_indices().nth(index)
                                        {
                                            let value = if ch == ' ' { "x" } else { " " };
                                            note.body
                                                .replace_range(byte..byte + ch.len_utf8(), value);
                                            changed = true;
                                        }
                                    }
                                }
                                changed |= output.response.changed();
                                if output.response.has_focus() {
                                    if let Some(range) = output.cursor_range {
                                        let index = range.primary.ccursor.index;
                                        let now = ui.input(|i| i.time);
                                        if index != self.cursor_char || output.response.changed() {
                                            self.cursor_char = index;
                                            self.caret_changed = now;
                                            ui.ctx().request_repaint();
                                        }
                                        if range.primary.ccursor.index
                                            == range.secondary.ccursor.index
                                        {
                                            let rect = output
                                                .galley
                                                .pos_from_cursor(&range.primary)
                                                .translate(output.galley_pos.to_vec2());
                                            let target = rect.min;
                                            let previous = if reduced_motion() {
                                                target
                                            } else {
                                                self.caret.unwrap_or(target)
                                            };
                                            let dt = ui.input(|i| i.stable_dt).clamp(0.0, 0.05);
                                            let distance = previous.distance(target);
                                            let pos = if distance > 90.0
                                                || (previous.y - target.y).abs()
                                                    > rect.height() * 1.5
                                            {
                                                target
                                            } else {
                                                previous.lerp(target, 1.0 - (-dt * 32.0).exp())
                                            };
                                            self.caret = Some(pos);
                                            let elapsed = (now - self.caret_changed).max(0.0);
                                            if reduced_motion()
                                                || elapsed < 0.8
                                                || elapsed % 1.1 < 0.8
                                            {
                                                ui.painter()
                                                    .with_clip_rect(output.text_clip_rect)
                                                    .line_segment(
                                                        [pos, pos + egui::vec2(0.0, rect.height())],
                                                        Stroke::new(2.0_f32, accent()),
                                                    );
                                            }
                                            if !reduced_motion() {
                                                if distance > 0.35 {
                                                    ui.ctx().request_repaint();
                                                } else {
                                                    ui.ctx().request_repaint_after(
                                                        std::time::Duration::from_millis(100),
                                                    );
                                                }
                                            }
                                        } else {
                                            self.caret = None;
                                            self.cursor_char = usize::MAX;
                                        }
                                    }
                                } else {
                                    self.caret = None;
                                }
                                for image in &note.attachments {
                                    if !note.body.contains(&format!("]({})", image.path)) {
                                        continue;
                                    }
                                    let cache_key = format!("{}:{}", note.id, image.path);
                                    let texture = self
                                        .image_cache
                                        .entry(cache_key.clone())
                                        .or_insert_with(|| {
                                            crate::document::preview(image).map(|data| {
                                                ui.ctx().load_texture(
                                                    cache_key,
                                                    data,
                                                    egui::TextureOptions::LINEAR,
                                                )
                                            })
                                        });
                                    if let Some(texture) = texture.as_ref() {
                                        let size = texture.size_vec2();
                                        let scale = (480.0_f32.min(ui.available_width().max(1.0))
                                            / size.x)
                                            .min(320.0 / size.y)
                                            .min(1.0);
                                        ui.add_space(8.0);
                                        ui.image((texture.id(), size * scale));
                                    } else {
                                        ui.label(
                                            RichText::new("Imagen no disponible").color(muted()),
                                        );
                                    }
                                }
                            }
                            if changed {
                                self.dirty = true;
                            }
                        } else {
                            self.empty_state(ui);
                        }
                    });
            });
    }

    fn empty_state(&mut self, ui: &mut egui::Ui) {
        ui.add_space(60.0);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new("Una página en blanco")
                    .font(crate::markdown::display_font(32.0))
                    .color(ink()),
            );
            ui.add_space(8.0);
            ui.label(RichText::new("Selecciona una nota o crea una nueva.").color(muted()));
            ui.add_space(18.0);
            if action_button(ui, Icon::Plus, "Crear nota", true) {
                self.new_note();
            }
        });
    }

    pub(super) fn show_dialogs(&mut self, ctx: &egui::Context) {
        if self.confirm_close {
            let mut visible = true;
            let mut choice = None;
            egui::Window::new("Cerrar T&M Notes")
                .open(&mut visible)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("Hay cambios sin guardar.");
                    ui.horizontal(|ui| {
                        if action_button(ui, Icon::Save, "Guardar y cerrar", true) {
                            choice = Some(true);
                        }
                        if action_button(ui, Icon::Close, "Descartar", false) {
                            choice = Some(false);
                        }
                    });
                });
            match choice {
                Some(save) => {
                    if save {
                        self.save();
                    }
                    if !save || !self.dirty {
                        self.confirm_close = false;
                        self.allow_close = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                None if !visible => self.confirm_close = false,
                None => {}
            }
        }
        if self.confirm_open {
            let mut choice = None;
            let mut visible = true;
            egui::Window::new("Cambios sin guardar")
                .open(&mut visible)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("Guarda los cambios antes de abrir otro archivo.");
                    ui.horizontal(|ui| {
                        if action_button(ui, Icon::Save, "Guardar y abrir", true) {
                            choice = Some(true);
                        }
                        if action_button(ui, Icon::Open, "Descartar", false) {
                            choice = Some(false);
                        }
                    });
                });
            if !visible {
                self.confirm_open = false;
                self.pending_path = None;
            }
            match choice {
                Some(true) => {
                    self.save();
                    if !self.dirty {
                        self.confirm_open = false;
                        self.finish_open();
                    }
                }
                Some(false) => {
                    self.confirm_open = false;
                    self.finish_open();
                }
                None => {}
            }
        }
        if let Some(parent) = self.linked_folder_parent.clone() {
            let mut visible = true;
            let mut create = false;
            egui::Window::new("Nueva carpeta en el cuaderno vinculado")
                .open(&mut visible)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("Nombre");
                    ui.text_edit_singleline(&mut self.linked_folder_name);
                    if ui.button("Crear carpeta").clicked()
                        && !self.linked_folder_name.trim().is_empty()
                    {
                        create = true;
                    }
                });
            if create {
                let name = self.linked_folder_name.trim().to_owned();
                self.linked_folder_parent = None;
                self.add_linked_folder(parent, name);
            } else if !visible {
                self.linked_folder_parent = None;
            }
        }
        if let Some(item) = self.delete_item.clone() {
            let mut visible = true;
            let mut remove = false;
            let mut cancel = false;
            let name = match &item {
                Item::Note(id) => self
                    .workspace
                    .note(id)
                    .map(|n| n.title.as_str())
                    .unwrap_or("nota"),
                Item::Folder(id) => self
                    .workspace
                    .folders
                    .iter()
                    .find(|f| &f.id == id)
                    .map(|f| f.name.as_str())
                    .unwrap_or("carpeta"),
            };
            egui::Window::new("Eliminar elemento")
                .open(&mut visible)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(format!("¿Eliminar «{}» del cuaderno?", name));
                    if matches!(item, Item::Folder(_)) {
                        ui.label("También se eliminará su contenido.");
                    }
                    ui.horizontal(|ui| {
                        if action_button(ui, Icon::Trash, "Eliminar", true) {
                            remove = true;
                        }
                        if action_button(ui, Icon::Close, "Cancelar", false) {
                            cancel = true;
                        }
                    });
                });
            if remove {
                self.remove_item(item);
                self.delete_item = None;
            } else if !visible || cancel {
                self.delete_item = None;
            }
        }
        if self.settings_open {
            let mut visible = true;
            let mut changed = false;
            let mut motion_changed = false;
            let mut show_licenses = false;
            egui::Window::new("Ajustes")
                .open(&mut visible)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(RichText::new("Apariencia").strong());
                    changed = ui.checkbox(&mut self.dark_mode, "Modo oscuro").changed();
                    motion_changed = ui
                        .checkbox(&mut self.reduced_motion, "Reducir movimiento")
                        .changed();
                    ui.separator();
                    ui.label(RichText::new("Atajos").strong());
                    ui.label("Ctrl/⌘ + S  ·  Guardar");
                    ui.label("Ctrl/⌘ + Mayús + S  ·  Guardar como");
                    ui.label("Supr  ·  Eliminar el elemento seleccionado");
                    ui.label("Clic derecho  ·  Abrir el menú contextual");
                    ui.separator();
                    if ui.button("Licencias de tipografías…").clicked() {
                        show_licenses = true;
                    }
                });
            self.settings_open = visible;
            if show_licenses {
                self.settings_open = false;
                self.licenses_open = true;
            }
            if motion_changed {
                set_reduced_motion(self.reduced_motion);
                write_reduced_motion(self.reduced_motion);
                ctx.request_repaint();
            }
            if changed {
                apply_theme(ctx, self.dark_mode);
                write_dark_mode(self.dark_mode);
            }
        }
        if self.licenses_open {
            let mut visible = true;
            egui::Window::new("Licencias y atribuciones de tipografías")
                .open(&mut visible)
                .collapsible(false)
                .resizable(true)
                .default_size(Vec2::new(560.0, 560.0))
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("Avisos de copyright y textos completos de licencia de las fuentes incluidas:");
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .max_height(480.0)
                        .show(ui, |ui| {
                            for (font, license) in FONT_LICENSES {
                                ui.heading(font);
                                ui.add(egui::Label::new(license).wrap());
                                ui.add_space(12.0);
                                ui.separator();
                            }
                        });
                });
            self.licenses_open = visible;
        }
        if let Some(message) = self.error.clone() {
            let mut visible = true;
            let mut close = false;
            egui::Window::new("No se pudo completar la operación")
                .open(&mut visible)
                .collapsible(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(RichText::new(message).color(error_color()));
                    if action_button(ui, Icon::Close, "Cerrar", false) {
                        close = true;
                    }
                });
            if !visible || close {
                self.error = None;
            }
        }
    }
}
