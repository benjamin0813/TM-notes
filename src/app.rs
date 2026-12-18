use crate::{
    archive,
    model::{Note, Workspace},
};
use eframe::egui::{
    self, Align, Color32, FontFamily, FontId, Layout, RichText, Sense, Stroke, Vec2,
};
use std::path::{Path, PathBuf};

const INK: Color32 = Color32::from_rgb(39, 43, 53);
const MUTED: Color32 = Color32::from_rgb(130, 136, 146);
const ACCENT: Color32 = Color32::from_rgb(102, 91, 214);
const CANVAS: Color32 = Color32::from_rgb(247, 247, 250);
const PAPER: Color32 = Color32::from_rgb(255, 255, 255);
const SOFT: Color32 = Color32::from_rgb(239, 239, 247);
const ERROR: Color32 = Color32::from_rgb(179, 60, 65);

pub struct NotesApp {
    workspace: Workspace,
    selected_note: Option<String>,
    selected_folder: Option<String>,
    current_path: Option<PathBuf>,
    search_query: String,
    dirty: bool,
    confirm_open: bool,
    status: String,
    error: Option<String>,
}

impl NotesApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(10.0, 10.0);
        style.visuals = egui::Visuals::light();
        style.visuals.panel_fill = CANVAS;
        style.visuals.window_fill = PAPER;
        style.visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
        style.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
        style.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
        style.visuals.widgets.active.bg_stroke = Stroke::NONE;
        cc.egui_ctx.set_style(style);

        let mut workspace = Workspace::new("Autor/a");
        let note_id = workspace.add_note("Bienvenido/a", None);
        if let Some(note) = workspace.note_mut(&note_id) {
            note.body = "# Tu espacio para escribir\n\nCrea notas de texto o Markdown y organízalas en carpetas.\n\nGuarda un cuaderno como **.mdfz** para conservar todas sus notas y carpetas en un único archivo comprimido.".to_owned();
        }

        Self {
            workspace,
            selected_note: Some(note_id),
            selected_folder: None,
            current_path: None,
            search_query: String::new(),
            dirty: false,
            confirm_open: false,
            status: "Tus notas se guardan en este dispositivo.".to_owned(),
            error: None,
        }
    }

    fn new_note(&mut self) {
        self.detach_plain_file();
        let id = self
            .workspace
            .add_note("Nueva nota", self.selected_folder.clone());
        self.selected_note = Some(id);
        self.dirty = true;
        self.status = "Nota creada.".to_owned();
    }

    fn new_folder(&mut self) {
        self.detach_plain_file();
        let id = self
            .workspace
            .add_folder("Carpeta nueva", self.selected_folder.clone());
        self.selected_folder = Some(id);
        self.dirty = true;
        self.status = "Carpeta creada. Puedes cambiar su nombre en el panel lateral.".to_owned();
    }

    fn detach_plain_file(&mut self) {
        if self
            .current_path
            .as_deref()
            .is_some_and(|path| !is_mdfz(path))
        {
            self.current_path = None;
        }
    }

    fn request_open(&mut self) {
        if self.dirty {
            self.confirm_open = true;
        } else {
            self.open_dialog();
        }
    }

    fn open_dialog(&mut self) {
        if let Some(path) = egui_file_dialog().pick_file() {
            match open_workspace(&path, &self.workspace.creator) {
                Ok((workspace, selected_note)) => {
                    self.workspace = workspace;
                    self.selected_note = selected_note;
                    self.selected_folder = None;
                    self.current_path = Some(path.clone());
                    self.dirty = false;
                    self.error = None;
                    self.status = format!("Abierto: {}", file_name(&path));
                }
                Err(error) => self.error = Some(error),
            }
        }
    }

    fn save(&mut self) {
        if let Some(path) = self.current_path.clone() {
            if is_mdfz(&path) {
                match archive::save(&path, &self.workspace) {
                    Ok(()) => self.saved(path),
                    Err(error) => self.error = Some(error),
                }
            } else if let Some(note) = self
                .selected_note
                .as_deref()
                .and_then(|id| self.workspace.note(id))
            {
                match std::fs::write(&path, &note.body) {
                    Ok(()) => self.saved(path),
                    Err(error) => {
                        self.error = Some(format!("No se pudo guardar el archivo: {error}"))
                    }
                }
            } else {
                self.error = Some("Selecciona una nota antes de guardar como texto.".to_owned());
            }
        } else {
            self.save_as();
        }
    }

    fn save_as(&mut self) {
        let dialog = rfd::FileDialog::new()
            .set_title("Guardar notas")
            .add_filter("Cuaderno T&M Notes", &["mdfz"])
            .add_filter("Markdown", &["md"])
            .add_filter("Texto", &["txt"])
            .set_file_name("Mis notas.mdfz");

        if let Some(path) = dialog.save_file() {
            let path = with_default_extension(path, "mdfz");
            if is_mdfz(&path) {
                match archive::save(&path, &self.workspace) {
                    Ok(()) => self.saved(path),
                    Err(error) => self.error = Some(error),
                }
            } else if let Some(note) = self
                .selected_note
                .as_deref()
                .and_then(|id| self.workspace.note(id))
            {
                match std::fs::write(&path, &note.body) {
                    Ok(()) => self.exported(path),
                    Err(error) => {
                        self.error = Some(format!("No se pudo guardar el archivo: {error}"))
                    }
                }
            } else {
                self.error = Some("Selecciona una nota para exportarla como texto.".to_owned());
            }
        }
    }

    fn saved(&mut self, path: PathBuf) {
        self.current_path = Some(path.clone());
        self.dirty = false;
        self.error = None;
        self.status = format!("Guardado: {}", file_name(&path));
    }

    fn exported(&mut self, path: PathBuf) {
        self.error = None;
        self.status = format!("Nota exportada: {} (solo contenido).", file_name(&path));
    }

    fn select_note(&mut self, id: String) {
        self.selected_folder = self
            .workspace
            .note(&id)
            .and_then(|note| note.folder_id.clone());
        self.selected_note = Some(id);
    }

    fn show_toolbar(&mut self, ctx: &egui::Context) {
        let mut action = None;
        egui::TopBottomPanel::top("toolbar")
            .frame(
                egui::Frame::new()
                    .fill(PAPER)
                    .inner_margin(egui::Margin::symmetric(22, 12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("T&M").size(21.0).strong().color(ACCENT));
                    ui.label(RichText::new("NOTES").size(13.0).strong().color(INK));
                    ui.add_space(18.0);
                    ui.separator();
                    ui.add_space(10.0);
                    if let Some(path) = &self.current_path {
                        ui.label(RichText::new(file_name(path)).size(13.0).color(MUTED));
                    } else {
                        ui.label(
                            RichText::new("Cuaderno sin guardar")
                                .size(13.0)
                                .color(MUTED),
                        );
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if action_button(ui, Icon::Save, "Guardar", true) {
                            action = Some(ToolbarAction::Save);
                        }
                        if action_button(ui, Icon::Open, "Abrir", false) {
                            action = Some(ToolbarAction::Open);
                        }
                        if action_button(ui, Icon::Folder, "Carpeta", false) {
                            action = Some(ToolbarAction::Folder);
                        }
                        if action_button(ui, Icon::Plus, "Nueva nota", false) {
                            action = Some(ToolbarAction::Note);
                        }
                    });
                });
            });

        match action {
            Some(ToolbarAction::Save) => self.save(),
            Some(ToolbarAction::Open) => self.request_open(),
            Some(ToolbarAction::Folder) => self.new_folder(),
            Some(ToolbarAction::Note) => self.new_note(),
            None => {}
        }
    }

    fn show_sidebar(&mut self, ctx: &egui::Context) {
        let mut selected_note = None;
        let mut selected_folder = None;
        egui::SidePanel::left("sidebar")
            .exact_width(272.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(250, 250, 252))
                    .inner_margin(egui::Margin {
                        left: 18,
                        right: 14,
                        top: 18,
                        bottom: 14,
                    }),
            )
            .show(ctx, |ui| {
                ui.label(RichText::new("BIBLIOTECA").size(11.0).strong().color(MUTED));
                ui.add_space(12.0);
                egui::Frame::new()
                    .fill(PAPER)
                    .corner_radius(egui::CornerRadius::same(12))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            icon(ui, Icon::Search, MUTED);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.search_query)
                                    .hint_text("Buscar notas")
                                    .font(FontId::new(13.0, FontFamily::Proportional))
                                    .frame(false),
                            );
                        });
                    });
                ui.add_space(18.0);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    render_tree(
                        ui,
                        &self.workspace,
                        None,
                        &self.search_query,
                        self.selected_note.as_deref(),
                        0,
                        &mut selected_note,
                        &mut selected_folder,
                    );
                    if self.workspace.notes.is_empty() && self.workspace.folders.is_empty() {
                        ui.label(RichText::new("Tu biblioteca está vacía.").color(MUTED));
                    }
                });
                if let Some(folder_id) = self.selected_folder.as_deref() {
                    if let Some(folder) = self.workspace.folder_mut(folder_id) {
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new("CARPETA SELECCIONADA")
                                .size(10.0)
                                .strong()
                                .color(MUTED),
                        );
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut folder.name)
                                    .font(FontId::new(13.0, FontFamily::Proportional))
                                    .hint_text("Nombre de carpeta")
                                    .frame(false),
                            )
                            .changed()
                        {
                            self.dirty = true;
                        }
                    }
                }
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(if self.dirty {
                            "Cambios sin guardar"
                        } else {
                            "Todo guardado"
                        })
                        .size(12.0)
                        .color(if self.dirty { ACCENT } else { MUTED }),
                    );
                });
            });

        if let Some(folder_id) = selected_folder {
            self.selected_folder = Some(folder_id);
            self.selected_note = None;
        }
        if let Some(note_id) = selected_note {
            self.select_note(note_id);
        }
    }

    fn show_editor(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(CANVAS)
                    .inner_margin(egui::Margin::symmetric(24, 20)),
            )
            .show(ctx, |ui| {
                if let Some(note_id) = self.selected_note.clone() {
                    let mut changed = false;
                    if let Some(note) = self.workspace.note_mut(&note_id) {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(
                                    if self.current_path.as_deref().is_some_and(is_mdfz) {
                                        "CUADERNO MDFZ"
                                    } else {
                                        "DOCUMENTO"
                                    },
                                )
                                .size(11.0)
                                .strong()
                                .color(ACCENT),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(if note.body.is_empty() {
                                        "Vacío"
                                    } else {
                                        "Markdown / texto"
                                    })
                                    .size(12.0)
                                    .color(MUTED),
                                );
                            });
                        });
                        ui.add_space(16.0);
                        if self.current_path.as_deref().is_none_or(is_mdfz) {
                            changed |= ui
                                .add(
                                    egui::TextEdit::singleline(&mut note.title)
                                        .font(FontId::new(28.0, FontFamily::Proportional))
                                        .text_color(INK)
                                        .hint_text("Título de la nota")
                                        .frame(false),
                                )
                                .changed();
                        } else {
                            ui.label(RichText::new(&note.title).size(28.0).strong().color(INK));
                        }
                        ui.add_space(14.0);
                        egui::Frame::new()
                            .fill(PAPER)
                            .corner_radius(egui::CornerRadius::same(18))
                            .inner_margin(egui::Margin {
                                left: 26,
                                right: 26,
                                top: 22,
                                bottom: 22,
                            })
                            .show(ui, |ui| {
                                let editor = egui::TextEdit::multiline(&mut note.body)
                                    .font(FontId::new(16.0, FontFamily::Proportional))
                                    .text_color(INK)
                                    .hint_text("Empieza a escribir…")
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(24)
                                    .frame(false);
                                changed |= ui.add_sized(ui.available_size(), editor).changed();
                            });
                    }
                    if changed {
                        self.dirty = true;
                    }
                } else {
                    self.empty_state(ui);
                }

                ui.add_space(12.0);
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        if self.current_path.as_deref().is_none_or(is_mdfz) {
                            ui.label(RichText::new("CREADOR").size(10.0).strong().color(MUTED));
                            let creator = ui.add(
                                egui::TextEdit::singleline(&mut self.workspace.creator)
                                    .font(FontId::new(12.0, FontFamily::Proportional))
                                    .desired_width(180.0)
                                    .frame(false),
                            );
                            if creator.changed() {
                                self.dirty = true;
                            }
                        } else {
                            ui.label(
                                RichText::new("El creador solo se guarda en .mdfz")
                                    .size(11.0)
                                    .color(MUTED),
                            );
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(self.status.as_str())
                                    .size(11.0)
                                    .family(FontFamily::Monospace)
                                    .color(MUTED),
                            );
                        });
                    });
                });
            });
    }

    fn empty_state(&mut self, ui: &mut egui::Ui) {
        ui.add_space(60.0);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new("Una página en blanco")
                    .size(25.0)
                    .strong()
                    .color(INK),
            );
            ui.add_space(8.0);
            ui.label(RichText::new("Selecciona una nota o crea una nueva.").color(MUTED));
            ui.add_space(18.0);
            if action_button(ui, Icon::Plus, "Crear nota", true) {
                self.new_note();
            }
        });
    }

    fn show_open_confirmation(&mut self, ctx: &egui::Context) {
        if !self.confirm_open {
            return;
        }

        let mut is_open = self.confirm_open;
        let mut choice = None;
        egui::Window::new("Cambios sin guardar")
            .open(&mut is_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label("¿Quieres guardar los cambios antes de abrir otro archivo?");
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if action_button(ui, Icon::Save, "Guardar y abrir", true) {
                        choice = Some(true);
                    }
                    if action_button(ui, Icon::Open, "Descartar", false) {
                        choice = Some(false);
                    }
                });
            });
        self.confirm_open = is_open;

        match choice {
            Some(true) => {
                self.save();
                if !self.dirty {
                    self.confirm_open = false;
                    self.open_dialog();
                }
            }
            Some(false) => {
                self.confirm_open = false;
                self.open_dialog();
            }
            None => {}
        }
    }

    fn show_error(&mut self, ctx: &egui::Context) {
        let Some(message) = self.error.clone() else {
            return;
        };
        egui::Window::new("No se pudo completar la operación")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(RichText::new(message).color(ERROR));
                ui.add_space(8.0);
                if action_button(ui, Icon::Close, "Cerrar", false) {
                    self.error = None;
                }
            });
    }
}

impl eframe::App for NotesApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.show_toolbar(ctx);
        self.show_sidebar(ctx);
        self.show_editor(ctx);
        self.show_open_confirmation(ctx);
        self.show_error(ctx);
    }
}

#[derive(Clone, Copy)]
enum ToolbarAction {
    Save,
    Open,
    Folder,
    Note,
}

#[derive(Clone, Copy)]
enum Icon {
    Plus,
    Folder,
    Open,
    Save,
    Search,
    Note,
    Close,
}

fn render_tree(
    ui: &mut egui::Ui,
    workspace: &Workspace,
    parent_id: Option<&str>,
    query: &str,
    selected_id: Option<&str>,
    depth: usize,
    selected_note: &mut Option<String>,
    selected_folder: &mut Option<String>,
) {
    let query = query.trim().to_lowercase();
    let folders: Vec<_> = workspace
        .folders
        .iter()
        .filter(|folder| folder.parent_id.as_deref() == parent_id)
        .map(|folder| (folder.id.clone(), folder.name.clone()))
        .collect();
    for (folder_id, folder_name) in folders {
        let response =
            egui::CollapsingHeader::new(RichText::new(folder_name).size(13.0).color(INK))
                .id_salt(format!("folder-{folder_id}"))
                .default_open(true)
                .show(ui, |ui| {
                    render_tree(
                        ui,
                        workspace,
                        Some(&folder_id),
                        &query,
                        selected_id,
                        depth + 1,
                        selected_note,
                        selected_folder,
                    );
                });
        if response.header_response.clicked() {
            *selected_folder = Some(folder_id);
        }
    }

    let notes: Vec<&Note> = workspace
        .notes
        .iter()
        .filter(|note| note.folder_id.as_deref() == parent_id)
        .filter(|note| {
            query.is_empty()
                || note.title.to_lowercase().contains(&query)
                || note.body.to_lowercase().contains(&query)
        })
        .collect();
    for note in notes {
        let left_indent = (depth as f32 * 12.0).min(36.0);
        ui.horizontal(|ui| {
            ui.add_space(left_indent);
            icon(ui, Icon::Note, MUTED);
            let label = if note.title.trim().is_empty() {
                "Sin título"
            } else {
                note.title.as_str()
            };
            if ui
                .selectable_label(selected_id == Some(note.id.as_str()), label)
                .clicked()
            {
                *selected_note = Some(note.id.clone());
            }
        });
    }
}

fn action_button(ui: &mut egui::Ui, glyph: Icon, label: &str, primary: bool) -> bool {
    let width = label.chars().count() as f32 * 7.2 + 46.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 38.0), Sense::click());
    let fill = if primary {
        ACCENT
    } else if response.hovered() {
        SOFT
    } else {
        Color32::TRANSPARENT
    };
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(12), fill);
    let color = if primary { Color32::WHITE } else { INK };
    paint_icon(ui, glyph, rect.left_top() + Vec2::new(13.0, 11.0), color);
    ui.painter().text(
        rect.left_center() + Vec2::new(33.0, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::new(13.0, FontFamily::Proportional),
        color,
    );
    response.clicked()
}

fn icon(ui: &mut egui::Ui, glyph: Icon, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
    paint_icon(ui, glyph, rect.left_top() + Vec2::new(2.0, 2.0), color);
}

fn paint_icon(ui: &egui::Ui, glyph: Icon, origin: egui::Pos2, color: Color32) {
    let painter = ui.painter();
    let stroke = Stroke::new(1.7_f32, color);
    let line = |from: [f32; 2], to: [f32; 2]| {
        painter.line_segment(
            [
                origin + Vec2::new(from[0], from[1]),
                origin + Vec2::new(to[0], to[1]),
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
        }
        Icon::Search => {
            painter.circle_stroke(origin + Vec2::new(6.0, 6.0), 4.2, stroke);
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
        Icon::Close => {
            line([2.0, 2.0], [12.0, 12.0]);
            line([12.0, 2.0], [2.0, 12.0]);
        }
    }
}

fn egui_file_dialog() -> rfd::FileDialog {
    rfd::FileDialog::new()
        .set_title("Abrir notas")
        .add_filter("Notas y cuadernos", &["mdfz", "md", "txt"])
}

fn open_workspace(path: &Path, creator: &str) -> Result<(Workspace, Option<String>), String> {
    if is_mdfz(path) {
        let workspace = archive::load(path)?;
        let selected = workspace.notes.first().map(|note| note.id.clone());
        Ok((workspace, selected))
    } else {
        let body = std::fs::read_to_string(path)
            .map_err(|error| format!("No se pudo leer el archivo de texto: {error}"))?;
        let mut workspace = Workspace::new(creator.to_owned());
        let title = path
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("Nueva nota")
            .to_owned();
        let note_id = workspace.add_note(title, None);
        if let Some(note) = workspace.note_mut(&note_id) {
            note.body = body;
        }
        Ok((workspace, Some(note_id)))
    }
}

fn is_mdfz(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("mdfz"))
}

fn with_default_extension(path: PathBuf, extension: &str) -> PathBuf {
    if path.extension().is_none() {
        path.with_extension(extension)
    } else {
        path
    }
}

fn file_name(path: &Path) -> &str {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("archivo")
}
