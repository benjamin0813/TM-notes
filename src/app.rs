use crate::{archive, model::Workspace};
use eframe::egui::{self, Align, Color32, FontFamily, FontId, Layout, RichText, Sense, Stroke, Vec2};
use std::{cell::Cell, collections::HashSet, path::{Path, PathBuf}};

thread_local! { static DARK: Cell<bool> = const { Cell::new(false) }; }
pub(crate) fn dark() -> bool { DARK.with(Cell::get) }
pub(crate) fn ink() -> Color32 { if dark() { Color32::from_rgb(228, 234, 246) } else { Color32::from_rgb(23, 32, 49) } }
pub(crate) fn muted() -> Color32 { if dark() { Color32::from_rgb(123, 136, 163) } else { Color32::from_rgb(91, 104, 128) } }
pub(crate) fn accent() -> Color32 { if dark() { Color32::from_rgb(61, 95, 181) } else { Color32::from_rgb(49, 78, 155) } }
pub(crate) fn canvas() -> Color32 { if dark() { Color32::from_rgb(10, 14, 24) } else { Color32::from_rgb(245, 247, 252) } }
pub(crate) fn paper() -> Color32 { canvas() }
fn sidebar() -> Color32 { canvas() }
fn border() -> Color32 { if dark() { Color32::from_rgb(36, 47, 68) } else { Color32::from_rgb(207, 215, 230) } }
pub(crate) fn soft() -> Color32 { if dark() { Color32::from_rgb(20, 26, 38) } else { Color32::from_rgb(230, 235, 247) } }
pub(crate) fn pill() -> Color32 { blend(canvas(), accent(), 0.16) }
fn error_color() -> Color32 { if dark() { Color32::from_rgb(255, 155, 143) } else { Color32::from_rgb(159, 54, 39) } }
fn apply_theme(ctx: &egui::Context, is_dark: bool) {
    DARK.with(|v| v.set(is_dark));
    let mut style = (*ctx.style()).clone();
    style.override_font_id = Some(crate::markdown::ui_font(13.0));
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.visuals = if is_dark { egui::Visuals::dark() } else { egui::Visuals::light() };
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
#[derive(Clone)]
enum Item { Note(String), Folder(String) }
#[derive(Clone)]
struct DragNote { id: String, linked: bool }
#[derive(Clone)]
struct DropTarget { folder: Option<String>, linked: bool }
enum TreeAction {
    Select(Item), Delete(Item), NewNote(String), NewFolder(String),
    StartDrag(DragNote), LinkedFolder(Option<String>), Root,
}
pub struct NotesApp {
    workspace: Workspace,
    selected_note: Option<String>,
    selected_folder: Option<String>,
    current_path: Option<PathBuf>,
    search_query: String,
    dirty: bool,
    confirm_open: bool,
    confirm_close: bool,
    allow_close: bool,
    status: String,
    error: Option<String>,
    dark_mode: bool,
    settings_open: bool,
    delete_item: Option<Item>,
    pending_path: Option<PathBuf>,
    caret: Option<egui::Pos2>,
    cursor_char: usize,
    caret_changed: f64,
    linked: Option<crate::library::LinkedNotebook>,
    dragging: Option<DragNote>,
    hover_target: Option<DropTarget>,
    image_cache: std::collections::HashMap<String, Option<egui::TextureHandle>>,
    linked_folder_parent: Option<Option<String>>,
    linked_folder_name: String,
    title_hover: bool,
    compact_library: bool,
}
impl NotesApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let dark_mode = read_dark_mode();
        crate::typography::install(&cc.egui_ctx);
        apply_theme(&cc.egui_ctx, dark_mode);
        crate::open_events::install(cc.egui_ctx.clone());
        let mut workspace = Workspace::new("Autor/a");
        let id = workspace.add_note("Bienvenido/a", None);
        if let Some(note) = workspace.note_mut(&id) {
            note.body = "# Tu espacio para escribir\n\nEscribe **negritas**, *cursivas* y `código` directamente en la página.\n\n> Tus notas se formatean mientras escribes.\n\n- [ ] Crea tu primera nota\n- [ ] Guarda tu cuaderno como .mdfz".to_owned();
        }
        let mut app = Self {
            workspace, selected_note: Some(id), selected_folder: None, current_path: None,
            search_query: String::new(), dirty: false, confirm_open: false, confirm_close: false, allow_close: false,
            status: "Listo para escribir".to_owned(), error: None,
            dark_mode, settings_open: false, delete_item: None, pending_path: None,
            caret: None, cursor_char: usize::MAX, caret_changed: 0.0,
            linked: None, dragging: None, hover_target: None, image_cache: Default::default(),
            linked_folder_parent: None, linked_folder_name: String::new(), title_hover: false, compact_library: false,
        };
        if let Some(path) = std::env::args_os().nth(1).map(PathBuf::from) { app.request_path(path); }
        app
    }
    fn new_note(&mut self) {
        self.detach_plain_file();
        let id = self
            .workspace
            .add_note("Nueva nota", self.selected_folder.clone());
        self.selected_note = Some(id);
        self.search_query.clear();
        self.caret = None;
        self.cursor_char = usize::MAX;
        self.dirty = true;
        self.status = "Nota creada.".to_owned();
    }

    fn new_folder(&mut self) {
        self.detach_plain_file();
        let id = self
            .workspace
            .add_folder("Carpeta nueva", self.selected_folder.clone());
        self.selected_folder = Some(id);
        self.selected_note = None;
        self.search_query.clear();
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
        self.pending_path = None;
        if self.dirty {
            self.confirm_open = true;
        } else {
            self.open_dialog();
        }
    }

    fn open_dialog(&mut self) {
        if let Some(path) = egui_file_dialog().pick_file() { self.load_path(path); }
    }
    fn request_path(&mut self, path: PathBuf) {
        if self.dirty {
            self.pending_path = Some(path);
            self.confirm_open = true;
        } else { self.load_path(path); }
    }
    fn load_path(&mut self, path: PathBuf) {
        match open_workspace(&path, &self.workspace.creator) {
            Ok((workspace, selected_note)) => {
                self.workspace = workspace;
                self.selected_note = selected_note;
                self.selected_folder = None;
                self.current_path = Some(path.clone());
                self.linked = None;
                self.image_cache.clear();
                self.caret = None;
                self.cursor_char = usize::MAX;
                self.search_query.clear();
                self.dirty = false;
                self.error = None;
                self.status = format!("Abierto: {}", file_name(&path));
            }
            Err(error) => self.error = Some(error),
        }
    }
    fn finish_open(&mut self) {
        if let Some(path) = self.pending_path.take() { self.load_path(path); }
        else { self.open_dialog(); }
    }
    fn delete_selected(&mut self) {
        self.delete_item = self.selected_note.clone().map(Item::Note)
            .or_else(|| self.selected_folder.clone().map(Item::Folder));
    }
    fn remove_item(&mut self, item: Item) {
        match item {
            Item::Note(id) => {
                self.workspace.notes.retain(|n| n.id != id);
                if self.selected_note.as_deref() == Some(&id) { self.selected_note = None; }
            }
            Item::Folder(id) => {
                let ids = descendant_ids(&self.workspace, id);
                self.workspace.notes.retain(|n| !n.folder_id.as_ref().is_some_and(|p| ids.contains(p)));
                self.workspace.folders.retain(|f| !ids.contains(&f.id));
                if self.selected_note.as_deref().is_some_and(|n| self.workspace.note(n).is_none()) { self.selected_note = None; }
                if self.selected_folder.as_ref().is_some_and(|f| ids.contains(f)) { self.selected_folder = None; }
            }
        }
        self.detach_plain_file();
        self.dirty = true;
        self.status = "Elemento eliminado del cuaderno".to_owned();
    }
    fn save(&mut self) {
        let Some(path) = self.current_path.clone() else { self.save_as(); return; };
        if is_mdfz(&path) {
            match archive::save(&path, &self.workspace) {
                Ok(()) => self.saved(path),
                Err(error) => self.error = Some(error),
            }
        } else if is_mdiz(&path) {
            let Some(note) = self.selected_note.as_deref().and_then(|id| self.workspace.note(id)) else {
                self.error = Some("Selecciona un documento para guardar.".into()); return;
            };
            match crate::document::save(&path, note) {
                Ok(()) => self.saved(path),
                Err(error) => self.error = Some(error),
            }
        } else {
            let Some(note) = self.selected_note.as_deref().and_then(|id| self.workspace.note(id)) else {
                self.error = Some("Selecciona una nota antes de guardar como texto.".into()); return;
            };
            if !note.attachments.is_empty() {
                self.save_as(); return;
            }
            match write_text(&path, &note.body) {
                Ok(()) => self.saved(path),
                Err(error) => self.error = Some(error),
            }
        }
    }

    fn save_as(&mut self) {
        let dialog = rfd::FileDialog::new().set_title("Guardar notas")
            .add_filter("Cuaderno T&M Notes", &["mdfz"])
            .add_filter("Markdown con imágenes", &["mdiz"])
            .add_filter("Markdown", &["md"]).add_filter("Texto", &["txt"])
            .set_file_name("Mis notas.mdfz");
        let Some(path) = dialog.save_file() else { return; };
        let path = with_default_extension(path, "mdfz");
        if is_mdfz(&path) {
            match archive::save(&path, &self.workspace) {
                Ok(()) => self.saved(path), Err(error) => self.error = Some(error),
            }
            return;
        }
        if !can_save_single(&self.workspace) {
            self.error = Some("Para guardar todas las notas y carpetas, elige un cuaderno .mdfz. Para un documento individual, usa Exportar .mdiz.".into());
            return;
        }
        let Some(note) = self.selected_note.as_deref().and_then(|id| self.workspace.note(id)) else {
            self.error = Some("Selecciona un documento para guardar.".into()); return;
        };
        let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
        let result = match extension.as_str() {
            "mdiz" => crate::document::save(&path, note),
            "md" | "markdown" | "txt" if note.attachments.is_empty() =>
                write_text(&path, &note.body),
            "md" | "markdown" | "txt" => Err("Usa .mdiz para conservar las imágenes.".into()),
            _ => Err("Elige un archivo .mdfz, .mdiz, .md o .txt.".into()),
        };
        match result { Ok(()) => self.saved(path), Err(error) => self.error = Some(error) }
    }

    fn saved(&mut self, path: PathBuf) {
        self.current_path = Some(path.clone());
        self.dirty = false;
        self.error = None;
        self.status = format!("Guardado: {}", file_name(&path));
    }

    fn exported(&mut self, path: PathBuf) {
        self.error = None;
        self.status = format!("Documento exportado: {}", file_name(&path));
    }

    fn link_notebook(&mut self, create: bool) {
        let path = if create {
            rfd::FileDialog::new().set_title("Crear cuaderno de destino")
                .add_filter("Cuaderno T&M Notes", &["mdfz"]).set_file_name("Nuevo cuaderno.mdfz").save_file()
                .map(|p| with_default_extension(p, "mdfz"))
        } else {
            rfd::FileDialog::new().set_title("Vincular cuaderno")
                .add_filter("Cuaderno T&M Notes", &["mdfz"]).pick_file()
        };
        let Some(path) = path else { return; };
        if !is_mdfz(&path) { self.error = Some("Elige un cuaderno .mdfz.".into()); return; }
        if self.current_path.as_ref().is_some_and(|p| same_path(p, &path)) {
            self.error = Some("Este cuaderno ya está abierto.".into()); return;
        }
        let result = if create {
            if path.exists() { self.error = Some("Elige un nombre nuevo para el cuaderno.".into()); return; }
            let workspace = Workspace::new(self.workspace.creator.clone());
            archive::save(&path, &workspace).map(|_| workspace)
        } else { archive::load(&path) };
        match result {
            Ok(workspace) => {
                self.status = format!("Cuaderno vinculado: {}", file_name(&path));
                self.linked = Some(crate::library::LinkedNotebook { path, workspace });
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn ensure_notebook(&mut self) -> bool {
        if self.current_path.as_deref().is_some_and(is_mdfz) { return true; }
        let Some(path) = rfd::FileDialog::new().set_title("Guardar el cuaderno actual antes de mover")
            .add_filter("Cuaderno T&M Notes", &["mdfz"]).set_file_name("Mis notas.mdfz").save_file() else { return false; };
        let path = with_default_extension(path, "mdfz");
        if !is_mdfz(&path) { self.error = Some("Elige un archivo .mdfz.".into()); return false; }
        if self.linked.as_ref().is_some_and(|linked| same_path(&linked.path, &path)) {
            self.error = Some("El destino ya está vinculado. Elige otro archivo.".into()); return false;
        }
        match archive::save(&path, &self.workspace) {
            Ok(()) => { self.saved(path); true }
            Err(error) => { self.error = Some(error); false }
        }
    }

    fn move_drop(&mut self, note: DragNote, target: DropTarget) {
        if note.linked == target.linked {
            if note.linked {
                if let Some(linked) = self.linked.as_mut() {
                    let mut next = match archive::load(&linked.path) { Ok(w) => w, Err(e) => { self.error = Some(e); return; } };
                    match next.place_note(&note.id, target.folder).and_then(|_| archive::save(&linked.path, &next)) {
                        Ok(()) => { linked.workspace = next; self.status = "Documento movido.".into(); }
                        Err(e) => self.error = Some(e),
                    }
                }
            } else {
                match self.workspace.place_note(&note.id, target.folder) {
                    Ok(()) => { self.dirty = true; self.status = "Documento movido. Guarda el cuaderno.".into(); }
                    Err(e) => self.error = Some(e),
                }
            }
            return;
        }
        if !self.ensure_notebook() { return; }
        let Some(path) = self.current_path.clone() else { return; };
        let Some(linked) = self.linked.as_mut() else { return; };
        if same_path(&path, &linked.path) { self.error = Some("Los cuadernos deben ser distintos.".into()); return; }
        match crate::library::transfer(&path, &mut self.workspace, linked, &note.id, note.linked, target.folder) {
            Ok(()) => {
                if note.linked {
                    self.selected_note = Some(note.id.clone());
                    self.selected_folder = self.workspace.note(&note.id).and_then(|n| n.folder_id.clone());
                } else if self.selected_note.as_deref() == Some(&note.id) { self.selected_note = None; }
                self.dirty = false;
                self.status = "Documento trasladado entre cuadernos.".into();
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn import_drop(&mut self, paths: Vec<PathBuf>, target: Option<DropTarget>) {
        let target = target.unwrap_or(DropTarget { folder: self.selected_folder.clone(), linked: false });
        if target.linked {
            let Some(linked) = self.linked.as_mut() else { return; };
            let result = archive::load(&linked.path).and_then(|mut next| {
                let count = crate::library::import_files(&mut next, &paths, target.folder)?;
                archive::save(&linked.path, &next)?;
                linked.workspace = next;
                Ok(count)
            });
            match result {
                Ok(n) => self.status = format!("Documentos añadidos al cuaderno vinculado: {n}."),
                Err(error) => self.error = Some(error),
            }
        } else {
            let mut next = self.workspace.clone();
            let old_len = next.notes.len();
            match crate::library::import_files(&mut next, &paths, target.folder.clone()) {
                Ok(n) => {
                    self.detach_plain_file();
                    self.selected_note = next.notes.get(old_len).map(|n| n.id.clone());
                    self.caret = None;
                    self.cursor_char = usize::MAX;
                    self.search_query.clear();
                    self.selected_folder = target.folder;
                    self.workspace = next;
                    self.dirty = true;
                    self.status = format!("Documentos añadidos: {n}. Guarda el cuaderno.");
                }
                Err(error) => self.error = Some(error),
            }
        }
    }

    fn add_linked_folder(&mut self, parent: Option<String>, name: String) {
        let Some(linked) = self.linked.as_mut() else { return; };
        let result = archive::load(&linked.path).and_then(|mut next| {
            if parent.as_ref().is_some_and(|id| !next.folders.iter().any(|f| &f.id == id)) {
                return Err("La carpeta superior ya no existe.".into());
            }
            next.add_folder(name, parent);
            archive::save(&linked.path, &next)?;
            linked.workspace = next;
            Ok(())
        });
        match result { Ok(()) => self.status = "Carpeta creada en el cuaderno vinculado.".into(), Err(e) => self.error = Some(e) }
    }

    fn select_note(&mut self, id: String) {
        self.caret = None;
        self.cursor_char = usize::MAX;
        self.selected_folder = self
            .workspace
            .note(&id)
            .and_then(|note| note.folder_id.clone());
        self.selected_note = Some(id);
    }

    fn show_toolbar(&mut self, ctx: &egui::Context) {
        let mut action = None;
        egui::TopBottomPanel::top("toolbar").show_separator_line(false).frame(
            egui::Frame::new().fill(canvas()).inner_margin(egui::Margin { left: 22, right: 18, top: 0, bottom: 0 })
        ).show(ctx, |ui| {
            intro(ui, "header-intro", 0.0, 0.7);
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 56.0), Layout::left_to_right(Align::Center), |ui| {
                logo_label(ui);
                tracked_label(ui, "NOTES", crate::markdown::ui_semibold(11.0), ink(), 1.5);
                if ui.ctx().screen_rect().width() <= 760.0 {
                    if toolbar_button(ui, Icon::Note, "Biblioteca", false) { action = Some(5); }
                }
                if ui.ctx().screen_rect().width() > 950.0 {
                ui.add_space(6.0);
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
                let pulse = if self.dirty { 0.55 + 0.45 * (ui.input(|i| i.time) as f32 * 4.8).sin() } else { 1.0 };
                ui.painter().circle_filled(dot.center(), 3.0, if self.dirty { accent().gamma_multiply(pulse) } else { muted() });
                ui.label(RichText::new(if self.dirty { "Cambios sin guardar" } else {
                    self.current_path.as_deref().map(file_name).unwrap_or("Cuaderno sin guardar")
                }).font(crate::markdown::ui_font(12.0)).color(muted()));
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if toolbar_button(ui, Icon::Settings, "Ajustes", false) { action = Some(4); }
                    if toolbar_button(ui, Icon::Save, "Guardar", true) { action = Some(0); }
                    if toolbar_button(ui, Icon::Open, "Abrir", false) { action = Some(1); }
                    if toolbar_button(ui, Icon::Folder, "Carpeta", false) { action = Some(2); }
                    if toolbar_button(ui, Icon::Plus, "Nueva nota", false) { action = Some(3); }
                });
            });
        });
        match action {
            Some(0) => self.save(), Some(1) => self.request_open(),
            Some(2) => self.new_folder(), Some(3) => self.new_note(),
            Some(4) => self.settings_open = true, Some(5) => self.compact_library = !self.compact_library, _ => {}
        }
        if self.dirty { ctx.request_repaint_after(std::time::Duration::from_millis(50)); }
    }
    fn show_sidebar(&mut self, ctx: &egui::Context) {
        if ctx.screen_rect().width() <= 760.0 && !self.compact_library { self.hover_target = None; return; }
        let mut action = None;
        let mut target = None;
        let mut link_action = None;
        let dragging = self.dragging.is_some();
        egui::SidePanel::left("sidebar").exact_width(250.0).resizable(false).show_separator_line(false).frame(
            egui::Frame::new().fill(sidebar()).inner_margin(egui::Margin { left: 14, right: 14, top: 0, bottom: 32 })
        ).show(ctx, |ui| {
            intro(ui, "sidebar-intro", 0.1, 0.8);
            ui.add_space(42.0);
            cap_label(ui, "Biblioteca");
            let search_bg = ui.painter().add(egui::Shape::Noop);
            let search_frame = egui::Frame::new().fill(Color32::TRANSPARENT).corner_radius(12)
                .inner_margin(egui::Margin::symmetric(12, 0)).show(ui, |ui| {
                ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 34.0), Layout::left_to_right(Align::Center), |ui| {
                    let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                    let response = ui.add(egui::TextEdit::singleline(&mut self.search_query).font(crate::markdown::ui_font(13.5))
                        .hint_text("Buscar notas").margin(egui::Margin::ZERO).frame(false).desired_width(ui.available_width()));
                    let focus = motion(ui, response.id.with("search-focus"), response.has_focus(), 0.65, true);
                    paint_icon_transformed(ui, Icon::Search, icon_rect.left_top()+Vec2::splat(2.0),
                        blend(muted(), accent(), focus.clamp(0.0,1.0)), 1.0+0.25*focus, -12.0_f32.to_radians()*focus);
                    response
                }).inner
            });
            let search = search_frame.inner;
            let focus = motion(ui, search.id.with("search-background"), search.has_focus(), 0.65, true);
            let hover = motion(ui, search.id.with("search-hover"), ui.rect_contains_pointer(search_frame.response.rect), 0.65, true);
            let rect = egui::Rect::from_center_size(search_frame.response.rect.center(), search_frame.response.rect.size()*(1.0+0.04*focus));
            if focus > 0.0 {
                ui.painter().rect_filled(rect.expand(4.0*focus), 14, Color32::from_rgba_unmultiplied(61, 95, 181, (30.0*focus.min(1.0)) as u8));
            }
            ui.painter().set(search_bg, egui::Shape::rect_filled(rect, 12, blend(soft(), if focus > 0.0 { canvas() } else { pill() }, focus.max(hover*0.5).clamp(0.0,1.0))));
            ui.add_space(9.0);
            let height = (ui.available_height() - 32.0).max(40.0);
            ui.allocate_ui(Vec2::new(ui.available_width(), height), |ui| {
                egui::ScrollArea::vertical().scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .auto_shrink([false, false]).show(ui, |ui| {
                    cap_label(ui, "Cuaderno actual");
                    let root = ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 20.0), Layout::left_to_right(Align::Center), |ui| {
                        ui.add_space(8.0);
                        ui.add(egui::Label::new(RichText::new("Raíz del cuaderno").font(crate::markdown::ui_medium(14.0)).color(accent())).sense(Sense::click()))
                    }).inner;
                    drop_zone(ui, &root, &mut target, DropTarget { folder: None, linked: false }, dragging);
                    link_cursor(ui, &root);
                    if root.clicked() { action = Some(TreeAction::Root); }
                    render_tree(ui, &self.workspace, None, &self.search_query,
                        self.selected_note.as_deref(), false, 0, &mut action, &mut target, dragging);
                    ui.add_space(10.0);
                    separator_line(ui);
                    ui.add_space(5.0);
                    ui.horizontal_wrapped(|ui| {
                        if chip_button(ui, "Vincular…").clicked() { link_action = Some(false); }
                        if chip_button(ui, "Nuevo destino…").clicked() { link_action = Some(true); }
                    });
                    if let Some(linked) = self.linked.as_ref() {
                        ui.add_space(12.0);
                        ui.push_id("linked-notebook", |ui| {
                            cap_label(ui, file_name(&linked.path));
                            ui.horizontal(|ui| {
                                if chip_button(ui, "+ Carpeta").clicked() { action = Some(TreeAction::LinkedFolder(None)); }
                            });
                            let root = ui.add_sized([ui.available_width(), 28.0],
                                egui::Label::new(RichText::new("Raíz del destino").color(accent())).sense(Sense::hover()));
                            drop_zone(ui, &root, &mut target, DropTarget { folder: None, linked: true }, dragging);
                            render_tree(ui, &linked.workspace, None, "", None, true, 0, &mut action, &mut target, dragging);
                        });
                    }
                    ui.add_space(8.0);
                    ui.add(egui::Label::new(RichText::new("Arrastra documentos a una carpeta o cuaderno.")
                        .font(crate::markdown::ui_font(11.5)).color(muted())).wrap());
                });
            });
            if self.selected_note.is_none() {
                if let Some(id) = self.selected_folder.as_deref() {
                    if let Some(folder) = self.workspace.folder_mut(id) {
                        ui.label(RichText::new("Carpeta seleccionada").font(crate::markdown::ui_font(11.5)).color(muted()));
                        if ui.text_edit_singleline(&mut folder.name).changed() { self.dirty = true; }
                    }
                }
            }
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(if self.dirty { "Sin guardar" } else { "Todo guardado" })
                .font(crate::markdown::ui_medium(11.5)).color(if self.dirty { accent() } else { muted() }))).on_hover_text(&self.status);
        });
        self.hover_target = target;
        match action {
            Some(TreeAction::Select(Item::Note(id))) => self.select_note(id),
            Some(TreeAction::Select(Item::Folder(id))) => { self.selected_folder = Some(id); self.selected_note = None; }
            Some(TreeAction::Root) => { self.selected_folder = None; self.selected_note = None; }
            Some(TreeAction::Delete(item)) => self.delete_item = Some(item),
            Some(TreeAction::NewNote(id)) => { self.selected_folder = Some(id); self.new_note(); }
            Some(TreeAction::NewFolder(id)) => { self.selected_folder = Some(id); self.new_folder(); }
            Some(TreeAction::StartDrag(note)) => { self.dragging = Some(note); }
            Some(TreeAction::LinkedFolder(parent)) => {
                self.linked_folder_parent = Some(parent);
                self.linked_folder_name = "Carpeta nueva".into();
            }
            None => {}
        }
        if let Some(create) = link_action { self.link_notebook(create); }
    }
    fn show_editor(&mut self, ctx: &egui::Context) {
        let margin = if ctx.screen_rect().width() <= 760.0 { egui::Margin::same(22) }
            else { egui::Margin { left: 56, right: 40, top: 58, bottom: 40 } };
        egui::CentralPanel::default().frame(
            egui::Frame::new().fill(canvas()).inner_margin(margin)
        ).show(ctx, |ui| {
            egui::ScrollArea::vertical().scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .auto_shrink([false, false]).show(ui, |ui| {
                let rise = intro(ui, "editor-intro", 0.15, 0.9);
                ui.add_space((1.0-rise)*22.0);
                let selected = self.selected_note.clone();
                let editable_title = self.current_path.as_deref().is_none_or(|p| is_mdfz(p) || is_mdiz(p));
                let mut changed = false;
                if let Some(id) = selected.as_deref() {
                    if let Some(note) = self.workspace.note_mut(id) {
                        ui.horizontal(|ui| {
                            tracked_label(ui, "DOCUMENTO", crate::markdown::ui_medium(11.5), accent(), 1.0);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let words = crate::markdown::word_count(&note.body);
                                ui.label(RichText::new(if words == 1 { "1 palabra".to_owned() } else { format!("{words} palabras") })
                                    .font(crate::markdown::ui_font(12.0)).color(muted()));
                            });
                        });
                        ui.add_space(16.0);
                        let title_hover = motion(ui, egui::Id::new(("title-hover", id)), self.title_hover, 0.6, false);
                        if editable_title {
                            let mut title_layout = |ui: &egui::Ui, text: &str, width: f32| {
                                let mut job = egui::text::LayoutJob::default();
                                job.wrap.max_width = width;
                                job.append(text, 0.0, egui::text::TextFormat {
                                    font_id: crate::markdown::display_font(44.0), color: ink(),
                                    extra_letter_spacing: -0.3 + 1.5*title_hover, ..Default::default()
                                });
                                ui.fonts(|fonts| fonts.layout_job(job))
                            };
                            let title = ui.add(egui::TextEdit::singleline(&mut note.title)
                                .font(crate::markdown::display_font(44.0)).text_color(ink())
                                .hint_text("Sin título").desired_width(f32::INFINITY).margin(egui::Margin::ZERO).frame(false).layouter(&mut title_layout));
                            self.title_hover = title.hovered() || title.has_focus();
                            changed |= title.changed();
                        } else {
                            ui.label(RichText::new(&note.title).font(crate::markdown::display_font(44.0)).color(ink()));
                        }
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            if chip_button(ui, "Adjuntar imagen…").clicked() {
                                if let Some(path) = rfd::FileDialog::new().add_filter("Imágenes PNG y JPEG", &["png", "jpg", "jpeg"]).pick_file() {
                                    match crate::document::attach_image(note, &path) {
                                        Ok(()) => changed = true, Err(error) => self.error = Some(error),
                                    }
                                }
                            }
                            if chip_button(ui, "Exportar .mdiz…").clicked() {
                                if let Some(path) = rfd::FileDialog::new().set_title("Exportar Markdown con imágenes")
                                    .add_filter("Markdown con imágenes", &["mdiz"]).set_file_name("Documento.mdiz").save_file() {
                                    let path = with_default_extension(path, "mdiz");
                                    if !is_mdiz(&path) { self.error = Some("Elige un archivo .mdiz.".into()); }
                                    else { match crate::document::save(&path, note) {
                                        Ok(()) => self.status = format!("Exportado: {}", file_name(&path)),
                                        Err(error) => self.error = Some(error),
                                    }}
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
                            let output = ui.scope(|ui| {
                                ui.visuals_mut().text_cursor.stroke = Stroke::NONE;
                                egui::TextEdit::multiline(&mut note.body).id_salt(("paper-editor", id))
                                    .font(crate::markdown::body_font(22.0)).text_color(ink())
                                    .hint_text("Empieza a escribir…").desired_width(f32::INFINITY).margin(egui::Margin::ZERO)
                                    .desired_rows(8).frame(false).layouter(&mut layouter).show(ui)
                            }).inner;
                            ui.painter().set(code_layer, egui::Shape::Vec(crate::markdown::code_shapes(
                                &output.galley, output.galley_pos, output.text_clip_rect, output.response.rect.width(),
                                ui.input(|i| i.pointer.hover_pos()), ui, output.response.id)));
                            let code_cursor = if output.response.has_focus() {
                                output.cursor_range.map_or(usize::MAX, |range| range.primary.ccursor.index)
                            } else { usize::MAX };
                            crate::markdown::code_controls(ui, &output.galley, output.galley_pos,
                                output.text_clip_rect, output.response.rect.width(), output.response.id, code_cursor);
                            crate::markdown::link_controls(ui, &output.galley, output.galley_pos, output.text_clip_rect, output.response.id);
                            if !output.response.changed() {
                                if let Some(index) = crate::markdown::document_controls(ui, &output.galley, output.galley_pos,
                                    output.text_clip_rect, output.response.id, code_cursor) {
                                    if let Some((byte, ch)) = note.body.char_indices().nth(index) {
                                        let value = if ch == ' ' { "x" } else { " " };
                                        note.body.replace_range(byte..byte+ch.len_utf8(), value);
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
                                    if range.primary.ccursor.index == range.secondary.ccursor.index {
                                        let rect = output.galley.pos_from_cursor(&range.primary).translate(output.galley_pos.to_vec2());
                                        let target = rect.min;
                                        let previous = self.caret.unwrap_or(target);
                                        let dt = ui.input(|i| i.stable_dt).clamp(0.0, 0.05);
                                        let distance = previous.distance(target);
                                        let pos = if distance > 90.0 || (previous.y-target.y).abs() > rect.height() * 1.5 {
                                            target
                                        } else { previous.lerp(target, 1.0 - (-dt * 32.0).exp()) };
                                        self.caret = Some(pos);
                                        let elapsed = (now - self.caret_changed).max(0.0);
                                        if elapsed < 0.8 || elapsed % 1.1 < 0.8 {
                                            ui.painter().with_clip_rect(output.text_clip_rect).line_segment(
                                                [pos, pos + egui::vec2(0.0, rect.height())], Stroke::new(2.0, accent()));
                                        }
                                        if distance > 0.35 { ui.ctx().request_repaint(); }
                                        else { ui.ctx().request_repaint_after(std::time::Duration::from_millis(100)); }
                                    } else { self.caret = None; self.cursor_char = usize::MAX; }
                                }
                            } else { self.caret = None; }
                            for image in &note.attachments {
                                if !note.body.contains(&format!("]({})", image.path)) { continue; }
                                let cache_key = format!("{}:{}", note.id, image.path);
                                let texture = self.image_cache.entry(cache_key.clone()).or_insert_with(|| {
                                    crate::document::preview(image).map(|data| ui.ctx().load_texture(
                                        cache_key, data, egui::TextureOptions::LINEAR))
                                });
                                if let Some(texture) = texture.as_ref() {
                                    let size = texture.size_vec2();
                                    let scale = (480.0_f32.min(ui.available_width().max(1.0)) / size.x).min(320.0 / size.y).min(1.0);
                                    ui.add_space(8.0);
                                    ui.image((texture.id(), size * scale));
                                } else {
                                    ui.label(RichText::new("Imagen no disponible").color(muted()));
                                }
                            }
                    }
                    if changed { self.dirty = true; }
                } else { self.empty_state(ui); }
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

    fn show_dialogs(&mut self, ctx: &egui::Context) {
        if self.confirm_close {
            let mut visible = true;
            let mut choice = None;
            egui::Window::new("Cerrar T&M Notes").open(&mut visible).collapsible(false).resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
                ui.label("Hay cambios sin guardar.");
                ui.horizontal(|ui| {
                    if action_button(ui, Icon::Save, "Guardar y cerrar", true) { choice = Some(true); }
                    if action_button(ui, Icon::Close, "Descartar", false) { choice = Some(false); }
                });
            });
            match choice {
                Some(save) => {
                    if save { self.save(); }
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
            egui::Window::new("Cambios sin guardar").open(&mut visible).collapsible(false).resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
                ui.label("Guarda los cambios antes de abrir otro archivo.");
                ui.horizontal(|ui| {
                    if action_button(ui, Icon::Save, "Guardar y abrir", true) { choice = Some(true); }
                    if action_button(ui, Icon::Open, "Descartar", false) { choice = Some(false); }
                });
            });
            if !visible { self.confirm_open = false; self.pending_path = None; }
            match choice {
                Some(true) => { self.save(); if !self.dirty { self.confirm_open = false; self.finish_open(); } }
                Some(false) => { self.confirm_open = false; self.finish_open(); }
                None => {}
            }
        }
        if let Some(parent) = self.linked_folder_parent.clone() {
            let mut visible = true;
            let mut create = false;
            egui::Window::new("Nueva carpeta en el cuaderno vinculado").open(&mut visible)
                .collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
                    ui.label("Nombre");
                    ui.text_edit_singleline(&mut self.linked_folder_name);
                    if ui.button("Crear carpeta").clicked() && !self.linked_folder_name.trim().is_empty() { create = true; }
                });
            if create {
                let name = self.linked_folder_name.trim().to_owned();
                self.linked_folder_parent = None;
                self.add_linked_folder(parent, name);
            } else if !visible { self.linked_folder_parent = None; }
        }
        if let Some(item) = self.delete_item.clone() {
            let mut visible = true;
            let mut remove = false;
            let mut cancel = false;
            let name = match &item {
                Item::Note(id) => self.workspace.note(id).map(|n| n.title.as_str()).unwrap_or("nota"),
                Item::Folder(id) => self.workspace.folders.iter().find(|f| &f.id == id).map(|f| f.name.as_str()).unwrap_or("carpeta"),
            };
            egui::Window::new("Eliminar elemento").open(&mut visible).collapsible(false).resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
                ui.label(format!("¿Eliminar «{}» del cuaderno?", name));
                if matches!(item, Item::Folder(_)) { ui.label("También se eliminará su contenido."); }
                ui.horizontal(|ui| {
                    if action_button(ui, Icon::Trash, "Eliminar", true) { remove = true; }
                    if action_button(ui, Icon::Close, "Cancelar", false) { cancel = true; }
                });
            });
            if remove { self.remove_item(item); self.delete_item = None; }
            else if !visible || cancel { self.delete_item = None; }
        }
        if self.settings_open {
            let mut visible = true;
            let mut changed = false;
            egui::Window::new("Ajustes").open(&mut visible).collapsible(false).resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
                ui.label(RichText::new("Apariencia").strong());
                changed = ui.checkbox(&mut self.dark_mode, "Modo oscuro").changed();
                ui.separator();
                ui.label(RichText::new("Atajos").strong());
                ui.label("Supr  ·  Eliminar el elemento seleccionado");
                ui.label("Clic derecho  ·  Abrir el menú contextual");
            });
            self.settings_open = visible;
            if changed { apply_theme(ctx, self.dark_mode); write_dark_mode(self.dark_mode); }
        }
        if let Some(message) = self.error.clone() {
            let mut visible = true;
            let mut close = false;
            egui::Window::new("No se pudo completar la operación").open(&mut visible).collapsible(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
                ui.label(RichText::new(message).color(error_color()));
                if action_button(ui, Icon::Close, "Cerrar", false) { close = true; }
            });
            if !visible || close { self.error = None; }
        }
    }
}
impl eframe::App for NotesApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) && self.dirty && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.confirm_close = true;
        }
        if let Some(path) = crate::open_events::take() { self.request_path(path); }
        if !self.settings_open && !self.confirm_open && !self.confirm_close && self.delete_item.is_none() && self.error.is_none() {
            let shortcut = ctx.input_mut(|i| {
                if i.consume_key(egui::Modifiers::COMMAND, egui::Key::S) { Some(0) }
                else if i.consume_key(egui::Modifiers::COMMAND, egui::Key::O) { Some(1) }
                else if i.consume_key(egui::Modifiers::COMMAND, egui::Key::N) { Some(2) }
                else { None }
            });
            match shortcut { Some(0) => self.save(), Some(1) => self.request_open(), Some(2) => self.new_note(), _ => {} }
        }
        if !self.settings_open && !self.confirm_open && !self.confirm_close && self.delete_item.is_none()
            && self.error.is_none() && !ctx.wants_keyboard_input()
            && ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
            self.delete_selected();
        }
        self.show_toolbar(ctx);
        self.show_sidebar(ctx);
        if ctx.input(|i| i.pointer.any_released()) {
            if let Some(note) = self.dragging.take() {
                if let Some(target) = self.hover_target.clone() { self.move_drop(note, target); }
            }
        }
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if !dropped.is_empty() { self.import_drop(dropped, self.hover_target.clone()); }
        self.show_editor(ctx);
        self.show_dialogs(ctx);
        #[cfg(target_os = "macos")]
        ctx.request_repaint_after(std::time::Duration::from_millis(150));
    }
}
fn settings_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let root = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let root = std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let root = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    root.map(|p| p.join("tm-notes").join("appearance"))
}
fn read_dark_mode() -> bool {
    settings_path().and_then(|p| std::fs::read_to_string(p).ok()).map(|s| s.trim() == "dark").unwrap_or(true)
}
fn write_dark_mode(dark_mode: bool) {
    if let Some(path) = settings_path() {
        if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
        let _ = std::fs::write(path, if dark_mode { "dark" } else { "light" });
    }
}
#[derive(Clone, Copy)]
enum Icon { Plus, Folder, Open, Save, Search, Note, Close, Settings, Trash }
fn drop_zone(ui: &egui::Ui, response: &egui::Response, target: &mut Option<DropTarget>, zone: DropTarget, dragging: bool) {
    if response.contains_pointer() {
        if dragging {
            ui.painter().rect_stroke(response.rect, 6, Stroke::new(1.5, accent()), egui::StrokeKind::Inside);
        }
        *target = Some(zone);
    }
}

fn render_tree(ui: &mut egui::Ui, workspace: &Workspace, parent: Option<&str>, query: &str,
    selected_note: Option<&str>, linked: bool, depth: usize, action: &mut Option<TreeAction>,
    target: &mut Option<DropTarget>, dragging: bool) {
    let query = query.trim().to_lowercase();
    let visible = matching_folders(workspace, &query);
    render_tree_inner(ui, workspace, parent, &query, selected_note, linked, depth, action, target, dragging, &visible);
}

fn matching_folders(workspace: &Workspace, query: &str) -> HashSet<String> {
    let mut visible = HashSet::new();
    if query.is_empty() { return visible; }
    let mut starts: Vec<&str> = workspace.folders.iter()
        .filter(|f| f.name.to_lowercase().contains(query)).map(|f| f.id.as_str()).collect();
    starts.extend(workspace.notes.iter()
        .filter(|n| n.title.to_lowercase().contains(query) || n.body.to_lowercase().contains(query))
        .filter_map(|n| n.folder_id.as_deref()));
    let parents: std::collections::HashMap<&str, Option<&str>> = workspace.folders.iter()
        .map(|f| (f.id.as_str(), f.parent_id.as_deref())).collect();
    for start in starts {
        let mut current = Some(start);
        while let Some(id) = current {
            if !visible.insert(id.to_owned()) { break; }
            current = parents.get(id).copied().flatten();
        }
    }
    visible
}

fn render_tree_inner(ui: &mut egui::Ui, workspace: &Workspace, parent: Option<&str>, query: &str,
    selected_note: Option<&str>, linked: bool, depth: usize, action: &mut Option<TreeAction>,
    target: &mut Option<DropTarget>, dragging: bool, visible: &HashSet<String>) {
    for folder in workspace.folders.iter().filter(|f| f.parent_id.as_deref() == parent)
        .filter(|f| query.is_empty() || visible.contains(&f.id)) {
        let id = folder.id.clone();
        let header = egui::CollapsingHeader::new(RichText::new(&folder.name).size(14.0).color(ink()))
            .id_salt(format!("folder-{linked}-{id}")).default_open(true).show(ui, |ui| {
                let child_query = if !query.is_empty() && folder.name.to_lowercase().contains(query) { "" } else { query };
                render_tree_inner(ui, workspace, Some(&id), child_query, selected_note, linked, depth + 1, action, target, dragging, visible);
            });
        link_cursor(ui, &header.header_response);
        drop_zone(ui, &header.header_response, target, DropTarget { folder: Some(id.clone()), linked }, dragging);
        if !linked && header.header_response.clicked() { *action = Some(TreeAction::Select(Item::Folder(id.clone()))); }
        header.header_response.context_menu(|ui| {
            if linked {
                if menu_entry(ui, Icon::Folder, "Nueva subcarpeta") { *action = Some(TreeAction::LinkedFolder(Some(id.clone()))); }
            } else {
                if menu_entry(ui, Icon::Plus, "Nueva nota") { *action = Some(TreeAction::NewNote(id.clone())); }
                if menu_entry(ui, Icon::Folder, "Nueva subcarpeta") { *action = Some(TreeAction::NewFolder(id.clone())); }
                ui.separator();
                if menu_entry(ui, Icon::Note, "Seleccionar / renombrar") { *action = Some(TreeAction::Select(Item::Folder(id.clone()))); }
                if menu_entry(ui, Icon::Trash, "Eliminar") { *action = Some(TreeAction::Delete(Item::Folder(id.clone()))); }
            }
        });
    }
    let query = query.trim().to_lowercase();
    for note in workspace.notes.iter().filter(|n| n.folder_id.as_deref() == parent)
        .filter(|n| query.is_empty() || n.title.to_lowercase().contains(&query) || n.body.to_lowercase().contains(&query)) {
        ui.horizontal(|ui| {
            ui.add_space((depth as f32 * 8.0).min(24.0));
            let selected = selected_note == Some(note.id.as_str());
            let id = ui.make_persistent_id(("note", linked, &note.id));
            let title = if note.title.trim().is_empty() { "Sin título" } else { &note.title };
            let response = tree_note_button(ui, title, selected, id);
            if response.drag_started() {
                *action = Some(TreeAction::StartDrag(DragNote { id: note.id.clone(), linked }));
            } else if response.clicked() && !linked {
                *action = Some(TreeAction::Select(Item::Note(note.id.clone())));
            }
            drop_zone(ui, &response, target, DropTarget { folder: note.folder_id.clone(), linked }, false);
            if !linked {
                response.context_menu(|ui| {
                    if menu_entry(ui, Icon::Note, "Abrir / renombrar") { *action = Some(TreeAction::Select(Item::Note(note.id.clone()))); }
                    if menu_entry(ui, Icon::Trash, "Eliminar") { *action = Some(TreeAction::Delete(Item::Note(note.id.clone()))); }
                });
            }
        });
    }
}
pub(crate) fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let a = a.to_array(); let b = b.to_array(); let t = t.clamp(0.0, 1.0);
    let c = |i: usize| (a[i] as f32 * (1.0-t) + b[i] as f32*t).round() as u8;
    Color32::from_rgba_unmultiplied(c(0), c(1), c(2), c(3))
}
fn menu_entry(ui: &mut egui::Ui, glyph: Icon, label: &str) -> bool {
    let clicked = action_button(ui, glyph, label, false);
    if clicked { ui.close_menu(); }
    clicked
}
// CSS timing curves used by the prototype, sampled by solving the x component.
fn bezier(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let curve = |u: f32, a: f32, b: f32| {
        let v = 1.0-u;
        3.0*v*v*u*a + 3.0*v*u*u*b + u*u*u
    };
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..16 {
        let mid = (lo+hi)*0.5;
        if curve(mid, x1, x2) < t { lo = mid; } else { hi = mid; }
    }
    curve((lo+hi)*0.5, y1, y2)
}
fn spring(t: f32) -> f32 { bezier(t, 0.3, 1.2, 0.5, 1.0) }
fn ease_out(t: f32) -> f32 { bezier(t, 0.16, 1.0, 0.3, 1.0) }

// Retain the current value when the pointer reverses direction mid-transition.
pub(crate) fn motion(ui: &egui::Ui, id: egui::Id, on: bool, duration: f64, elastic: bool) -> f32 {
    let now = ui.input(|i| i.time);
    let target = if on { 1.0_f32 } else { 0.0_f32 };
    let key = id.with("motion");
    let (start, from, to) = ui.ctx().data_mut(|d| {
        let (start, from, to) = d.get_temp::<(f64, f32, f32)>(key).unwrap_or((now, 0.0, 0.0));
        if to != target {
            let t = ((now-start)/duration) as f32;
            let k = if elastic { spring(t) } else { ease_out(t) };
            let current = from + (to-from)*k;
            let next = (now, current, target);
            d.insert_temp(key, next);
            next
        } else { (start, from, to) }
    });
    if from == to { return to; }
    let t = ((now-start)/duration).clamp(0.0, 1.0) as f32;
    if t < 1.0 { ui.ctx().request_repaint(); }
    from + (to-from) * if elastic { spring(t) } else { ease_out(t) }
}
pub(crate) fn link_cursor(ui: &egui::Ui, response: &egui::Response) {
    if response.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
}
// Rounded, feathered light follows the pointer without hard rectangular edges.
// Paint effects with the same rounded outline as their button, with a one-pixel
// coverage ramp at the edge. Rectangular painter clips cannot mask rounded corners.
fn rounded_effect(ui: &egui::Ui, rect: egui::Rect, radius: f32, rgb: [u8; 3], opacity: impl Fn(egui::Pos2) -> f32) {
    if !rect.is_positive() { return; }
    let ppp = ui.ctx().pixels_per_point().max(1.0);
    let radius = radius.min(rect.width()*0.5).min(rect.height()*0.5).max(0.0);
    let half = rect.size()*0.5;
    let bounds = rect.expand(1.0/ppp);
    let step = 1.0/ppp;
    let nx = (bounds.width()/step).ceil().max(1.0) as u32;
    let ny = (bounds.height()/step).ceil().max(1.0) as u32;
    let mut mesh = egui::Mesh::default();
    for y in 0..=ny {
        for x in 0..=nx {
            let pos = bounds.min + Vec2::new(bounds.width()*x as f32/nx as f32, bounds.height()*y as f32/ny as f32);
            let q = (pos-rect.center()).abs() - (half-Vec2::splat(radius));
            let outside = Vec2::new(q.x.max(0.0), q.y.max(0.0)).length();
            let sdf = outside + q.x.max(q.y).min(0.0) - radius;
            let coverage = (0.5-sdf*ppp).clamp(0.0, 1.0);
            let alpha = (opacity(pos)*coverage).clamp(0.0, 255.0) as u8;
            mesh.colored_vertex(pos, Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], alpha));
            if x > 0 && y > 0 {
                let i = y*(nx+1)+x;
                mesh.add_triangle(i, i-1, i-(nx+1));
                mesh.add_triangle(i-1, i-(nx+2), i-(nx+1));
            }
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

fn hover_light(ui: &egui::Ui, rect: egui::Rect, amount: f32, radius: f32) {
    if amount <= 0.0 { return; }
    let p = ui.input(|i| i.pointer.hover_pos()).unwrap_or(rect.center());
    rounded_effect(ui, rect, radius, [61, 95, 181], |pos| {
        95.0*amount.clamp(0.0, 1.0)*(1.0-pos.distance(p)/77.0).clamp(0.0, 1.0).powi(2)
    });
}

// Layer soft rounded silhouettes from the outside inward to approximate a blurred shadow.
fn button_shadow(ui: &egui::Ui, rect: egui::Rect, amount: f32) {
    let amount = amount.clamp(0.0, 1.0);
    if amount <= 0.0 { return; }
    let painter = ui.painter().with_clip_rect(ui.ctx().screen_rect());
    let base = rect.translate(Vec2::new(0.0, 5.0*amount));
    let radius = (rect.height()*0.5).min(18.0);
    for n in (0..=14).rev() {
        let t = n as f32 / 14.0;
        let spread = (1.0+10.0*t)*amount;
        let alpha = (10.0*amount*(1.0-t*0.88)) as u8;
        painter.rect_filled(base.expand(spread), (radius+spread).round() as u8, Color32::from_black_alpha(alpha));
    }
}
fn save_sweep(ui: &egui::Ui, response: &egui::Response, rect: egui::Rect) {
    let now = ui.input(|i| i.time);
    let key = response.id.with("sweep-start");
    let start = ui.ctx().data_mut(|d| {
        let previous = d.get_temp::<(bool, f64)>(key).unwrap_or((false, now));
        let next = if response.hovered() && !previous.0 { (true, now) } else { (response.hovered(), previous.1) };
        d.insert_temp(key, next);
        next.1
    });
    let t = ((now-start)/1.0).clamp(0.0, 1.0) as f32;
    if !response.hovered() || t >= 1.0 { return; }
    let progress = bezier(t, 0.4, 0.0, 0.2, 1.0);
    let center = rect.left() - rect.width()*0.4 + rect.width()*1.8*progress;
    let alpha = (t/0.18).min((1.0-t)/0.18).clamp(0.0, 1.0);
    rounded_effect(ui, rect, 18.0, [255, 255, 255], |pos| {
        let skewed_x = pos.x + (pos.y-rect.center().y)*0.36;
        let band = (1.0-(skewed_x-center).abs()/(rect.width()*0.2)).clamp(0.0, 1.0);
        140.0*alpha*band*band
    });
    ui.ctx().request_repaint();
}

fn intro(ui: &mut egui::Ui, id: &'static str, delay: f64, duration: f64) -> f32 {
    let key = egui::Id::new(id);
    let now = ui.input(|i| i.time);
    let start = ui.ctx().data_mut(|d| {
        if let Some(start) = d.get_temp::<f64>(key) { start }
        else { d.insert_temp(key, now); now }
    });
    let t = ((now-start-delay)/duration).clamp(0.0, 1.0) as f32;
    let eased = ease_out(t);
    ui.set_opacity(eased);
    if t < 1.0 { ui.ctx().request_repaint(); }
    eased
}

fn logo_label(ui: &mut egui::Ui) {
    let key = egui::Id::new("logo-hover");
    let was_hovered = ui.ctx().data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
    let hover = motion(ui, key, was_hovered, 0.5, true);
    let response = tracked_label(ui, "T&M", crate::markdown::display_font(24.0), accent(), 0.5+3.5*hover);
    if response.hovered() != was_hovered {
        ui.ctx().data_mut(|d| d.insert_temp(key, response.hovered()));
        ui.ctx().request_repaint();
    }
    if hover > 0.0 {
        ui.painter().rect_filled(response.rect.expand(2.0), 8,
            Color32::from_rgba_unmultiplied(61, 95, 181, (12.0*hover.min(1.0)) as u8));
    }
}

fn tracked_label(ui: &mut egui::Ui, text: &str, font: FontId, color: Color32, spacing: f32) -> egui::Response {
    let mut job = egui::text::LayoutJob::default();
    job.append(text, 0.0, egui::text::TextFormat { font_id: font, color,
        extra_letter_spacing: spacing, ..Default::default() });
    ui.label(job)
}

fn cap_label(ui: &mut egui::Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        let id = ui.make_persistent_id(("caption", text));
        let was_hovered = ui.ctx().data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
        let hover = motion(ui, id, was_hovered, 0.4, false);
        let response = tracked_label(ui, &text.to_uppercase(), crate::markdown::ui_semibold(10.5),
            blend(muted(), accent(), hover.clamp(0.0,1.0)), 1.2+1.2*hover);
        if response.hovered() != was_hovered {
            ui.ctx().data_mut(|d| d.insert_temp(id, response.hovered()));
            ui.ctx().request_repaint();
        }
    });
}

fn separator_line(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    for i in 0..24 {
        let t = (i as f32 + 0.5) / 24.0;
        let c = blend(canvas(), border(), (t * std::f32::consts::PI).sin());
        ui.painter().line_segment([egui::pos2(rect.left()+rect.width()*i as f32/24.0, rect.center().y),
            egui::pos2(rect.left()+rect.width()*(i+1) as f32/24.0, rect.center().y)], Stroke::new(1.0, c));
    }
}

fn button_ripple(ui: &egui::Ui, response: &egui::Response, rect: egui::Rect, radius: f32) {
    let id = response.id.with("ripple");
    let now = ui.input(|i| i.time);
    if response.hovered() && ui.input(|i| i.pointer.any_pressed()) {
        let position = ui.input(|i| i.pointer.interact_pos()).unwrap_or(rect.center());
        ui.ctx().data_mut(|d| d.insert_temp(id, (now, position)));
    }
    if let Some((start, pos)) = ui.ctx().data(|d| d.get_temp::<(f64, egui::Pos2)>(id)) {
        let t = ((now-start) / 0.7).clamp(0.0, 1.0) as f32;
        if t < 1.0 {
            let k = ease_out(t);
            let radius_px = (130.0*k).max(0.1);
            rounded_effect(ui, rect, radius, [215, 228, 255], |point| {
                let falloff = (1.0-point.distance(pos)/(radius_px*0.65)).clamp(0.0, 1.0);
                75.0*(1.0-k)*falloff
            });
            ui.ctx().request_repaint();
        }
    }
}
fn chip_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let font = crate::markdown::ui_font(12.5);
    let width = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font.clone(), ink()).size().x) + 24.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 27.0), Sense::click());
    link_cursor(ui, &response);
    let hover = motion(ui, response.id, response.hovered(), 0.6, true);
    let press = motion(ui, response.id.with("press"), response.is_pointer_button_down_on(), 0.3, true);
    let painted = egui::Rect::from_center_size(rect.center()+Vec2::new(0.0, -3.0*hover), rect.size()*(1.0+0.08*hover-0.14*press));
    button_shadow(ui, painted, hover * 0.8);
    ui.painter().rect_filled(painted, 9, blend(soft(), pill(), hover.clamp(0.0,1.0)));
    hover_light(ui, painted, hover, 9.0);
    let mut font = font;
    font.size *= 1.0+0.08*hover-0.14*press;
    ui.painter().text(painted.center(), egui::Align2::CENTER_CENTER, label, font,
        blend(ink(), accent(), hover.clamp(0.0,1.0)));
    button_ripple(ui, &response, painted, 9.0);
    response
}
fn toolbar_button(ui: &mut egui::Ui, glyph: Icon, label: &str, primary: bool) -> bool {
    if ui.ctx().screen_rect().width() > 760.0 { return action_button(ui, glyph, label, primary); }
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    link_cursor(ui, &response);
    let hover = motion(ui, response.id, response.hovered(), 0.6, true);
    let painted = egui::Rect::from_center_size(rect.center()+Vec2::new(0.0,-3.0*hover), rect.size()*(1.0+0.07*hover));
    button_shadow(ui, painted, hover);
    if primary || hover > 0.0 {
        ui.painter().rect_filled(painted, 17, if primary { accent() } else { soft() });
    }
    if primary { save_sweep(ui, &response, painted); } else { hover_light(ui, painted, hover, 17.0); }
    let angle = icon_angle(glyph, hover);
    paint_icon_transformed(ui, glyph, painted.center()-Vec2::splat(7.0), if primary {
        Color32::from_rgb(242, 246, 255)
    } else { blend(ink(), accent(), hover.clamp(0.0,1.0)) }, 1.0+0.3*hover, angle);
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
fn action_button(ui: &mut egui::Ui, glyph: Icon, label: &str, primary: bool) -> bool {
    let font = crate::markdown::ui_medium(13.5);
    let width = ui.fonts(|f| f.layout_no_wrap(label.to_owned(), font.clone(), ink()).size().x) + 51.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::click());
    link_cursor(ui, &response);
    let hover = motion(ui, response.id, response.hovered(), 0.6, true);
    let press = motion(ui, response.id.with("press"), response.is_pointer_button_down_on(), 0.3, true);
    let scale = 1.0+0.07*hover-0.13*press;
    let painted = egui::Rect::from_center_size(rect.center()+Vec2::new(0.0,-3.0*hover), rect.size()*scale);
    button_shadow(ui, painted, hover);
    let fill = if primary { accent() } else { blend(Color32::TRANSPARENT, soft(), hover.clamp(0.0,1.0)) };
    ui.painter().rect_filled(painted, 18, fill);
    if primary { save_sweep(ui, &response, painted); } else { hover_light(ui, painted, hover, 18.0); }
    let color = if primary { Color32::from_rgb(242, 246, 255) } else { blend(ink(), accent(), hover.clamp(0.0,1.0)) };
    let center = painted.left_center() + Vec2::new(17.0*scale, -hover);
    paint_icon_transformed(ui, glyph, center - Vec2::splat(7.0), color, 1.0+0.3*hover, icon_angle(glyph, hover));
    let mut font = font; font.size *= scale;
    ui.painter().text(painted.left_center()+Vec2::new(33.0*scale, 0.0), egui::Align2::LEFT_CENTER, label, font, color);
    button_ripple(ui, &response, painted, 18.0);
    response.clicked()
}
fn gradient_row(ui: &egui::Ui, rect: egui::Rect, amount: f32) {
    let mut mesh = egui::Mesh::default();
    let left = blend(canvas(), accent(), 0.24*amount);
    let right = blend(canvas(), accent(), 0.04*amount);
    mesh.colored_vertex(rect.center(), blend(left, right, 0.5));
    let radius = 10.0_f32.min(rect.height()*0.5);
    let corners = [
        (egui::pos2(rect.left()+radius, rect.top()+radius), std::f32::consts::PI),
        (egui::pos2(rect.right()-radius, rect.top()+radius), 1.5*std::f32::consts::PI),
        (egui::pos2(rect.right()-radius, rect.bottom()-radius), 0.0),
        (egui::pos2(rect.left()+radius, rect.bottom()-radius), 0.5*std::f32::consts::PI),
    ];
    for (center, start) in corners {
        for step in 0..=5 {
            let angle = start + step as f32 * std::f32::consts::FRAC_PI_2 / 5.0;
            let p = center + Vec2::angled(angle)*radius;
            let t = ((p.x-rect.left())/rect.width()).clamp(0.0, 1.0);
            mesh.colored_vertex(p, blend(left, right, t));
        }
    }
    let count = mesh.vertices.len() as u32;
    for i in 1..count { mesh.add_triangle(0, i, if i+1 == count { 1 } else { i+1 }); }
    ui.painter().add(egui::Shape::mesh(mesh));
}

fn tree_note_button(ui: &mut egui::Ui, title: &str, selected: bool, id: egui::Id) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click_and_drag());
    link_cursor(ui, &response);
    let hover = motion(ui, id, response.hovered(), 0.6, true);
    let active = motion(ui, id.with("active"), selected, 0.3, false);
    let press = motion(ui, id.with("press"), response.is_pointer_button_down_on(), 0.3, true);
    let painted = egui::Rect::from_center_size(rect.center()+Vec2::new(7.0*hover, 0.0), rect.size()*(1.0-0.05*press));
    if active > 0.0 { gradient_row(ui, painted, active); }
    else if hover > 0.0 { ui.painter().rect_filled(painted, 10, soft().gamma_multiply(hover.clamp(0.0,1.0))); }
    hover_light(ui, painted, hover, 10.0);
    let painter = ui.painter().with_clip_rect(rect.union(painted));
    painter.text(painted.left_center()+Vec2::new(12.0+4.0*hover, 0.0), egui::Align2::LEFT_CENTER, title,
        crate::markdown::ui_font(13.5), if selected { Color32::WHITE } else { ink() });
    if active > 0.0 || hover > 0.0 {
        let time = ui.input(|i| i.time) as f32;
        let pulse = if selected { 0.775 + 0.225*(time*std::f32::consts::TAU/2.4).cos() } else { hover*0.7 };
        painter.circle_filled(painted.right_center()-Vec2::new(13.0, 0.0), 3.0*pulse, accent());
        if selected { ui.ctx().request_repaint_after(std::time::Duration::from_millis(16)); }
    }
    response
}

fn icon(ui: &mut egui::Ui, glyph: Icon, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
    paint_icon(ui, glyph, rect.left_top() + Vec2::new(2.0, 2.0), color);
}

fn paint_icon(ui: &egui::Ui, glyph: Icon, origin: egui::Pos2, color: Color32) {
    paint_icon_transformed(ui, glyph, origin, color, 1.0, 0.0);
}

fn paint_icon_transformed(ui: &egui::Ui, glyph: Icon, origin: egui::Pos2, color: Color32, scale: f32, angle: f32) {
    let painter = ui.painter();
    let stroke = Stroke::new(1.2_f32 * scale, color);
    let (sin, cos) = angle.sin_cos();
    let point = |v: Vec2| {
        let p = (v - Vec2::splat(7.0)) * scale;
        origin + Vec2::splat(7.0) + Vec2::new(p.x*cos-p.y*sin, p.x*sin+p.y*cos)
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
            painter.circle_stroke(point(Vec2::new(6.0, 6.0)), 4.2*scale, stroke);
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
                for (offset, radius) in [(0.0_f32, 5.2_f32), (0.22, 7.0), (0.55, 7.0), (0.78, 5.2)] {
                    let angle = (tooth as f32 + offset) * std::f32::consts::TAU / 8.0;
                    points.push(point(Vec2::splat(7.0) + Vec2::angled(angle) * radius));
                }
            }
            for i in 0..points.len() {
                painter.line_segment([points[i], points[(i + 1) % points.len()]], Stroke::new(1.2*scale, color));
            }
            painter.circle_stroke(center, 2.25*scale, Stroke::new(1.35, color));
        }
        Icon::Trash => {
            line([2.0,4.0],[13.0,4.0]); line([5.0,2.0],[10.0,2.0]);
            line([4.0,5.0],[5.0,13.0]); line([5.0,13.0],[11.0,13.0]);
            line([11.0,13.0],[12.0,5.0]); line([7.0,6.0],[7.0,11.0]);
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
        .add_filter("Notas y cuadernos", &["mdfz", "mdiz", "md", "markdown", "txt"])
}

fn open_workspace(path: &Path, creator: &str) -> Result<(Workspace, Option<String>), String> {
    if is_mdfz(path) {
        let workspace = archive::load(path)?;
        let selected = workspace.notes.first().map(|note| note.id.clone());
        return Ok((workspace, selected));
    }
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let mut workspace = Workspace::new(creator.to_owned());
    if extension == "mdiz" || extension == "md" || extension == "markdown" {
        let note = if extension == "mdiz" { crate::document::load(path)? } else { crate::document::import_markdown(path)? };
        let id = note.id.clone();
        workspace.notes.push(note);
        return Ok((workspace, Some(id)));
    }
    let body = std::fs::read_to_string(path)
        .map_err(|error| format!("No se pudo leer el archivo de texto: {error}"))?;
    let title = path.file_stem().and_then(|n| n.to_str()).unwrap_or("Nueva nota").to_owned();
    let id = workspace.add_note(title, None);
    workspace.note_mut(&id).unwrap().body = body;
    Ok((workspace, Some(id)))
}

fn can_save_single(workspace: &Workspace) -> bool {
    workspace.notes.len() == 1 && workspace.folders.is_empty()
}

fn write_text(path: &Path, body: &str) -> Result<(), String> {
    crate::document::write_atomic(path, |temp|
        std::fs::write(temp, body).map_err(|e| format!("No se pudo guardar el archivo: {e}")))
}

fn same_path(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}
fn is_mdiz(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("mdiz"))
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

fn descendant_ids(workspace: &Workspace, root: String) -> HashSet<String> {
    let mut ids = HashSet::from([root]);
    loop {
        let before = ids.len();
        for folder in &workspace.folders {
            if folder.parent_id.as_ref().is_some_and(|p| ids.contains(p)) { ids.insert(folder.id.clone()); }
        }
        if ids.len() == before { return ids; }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_document_save_preserves_notebooks() {
        let mut workspace = Workspace::new("Prueba");
        assert!(!can_save_single(&workspace));
        workspace.add_note("Una", None);
        assert!(can_save_single(&workspace));
        workspace.add_folder("Carpeta", None);
        assert!(!can_save_single(&workspace));
    }

    #[test]
    fn search_keeps_matching_folder_ancestors() {
        let mut workspace = Workspace::new("Prueba");
        let root = workspace.add_folder("Raíz", None);
        let child = workspace.add_folder("Hija", Some(root.clone()));
        let other = workspace.add_folder("Otra", None);
        workspace.add_note("Aguja", Some(child.clone()));
        let visible = matching_folders(&workspace, "aguja");
        assert!(visible.contains(&root) && visible.contains(&child));
        assert!(!visible.contains(&other));
    }

    #[test]
    fn nested_folder_ids_exclude_siblings() {
        let mut workspace = Workspace::new("Prueba");
        let root = workspace.add_folder("Raíz", None);
        let child = workspace.add_folder("Hija", Some(root.clone()));
        let nested = workspace.add_folder("Nieta", Some(child.clone()));
        let other = workspace.add_folder("Otra", None);
        let ids = descendant_ids(&workspace, root.clone());
        assert!(ids.contains(&root) && ids.contains(&child) && ids.contains(&nested));
        assert!(!ids.contains(&other));
    }

    #[test]
    fn opens_saved_notebook_with_nested_notes() {
        let mut workspace = Workspace::new("Prueba");
        let folder = workspace.add_folder("Carpeta", None);
        let note = workspace.add_note("Nota", Some(folder));
        workspace.note_mut(&note).unwrap().body = "Contenido".to_owned();
        let path = std::env::temp_dir().join(format!("tm-notes-test-{}.mdfz", uuid::Uuid::new_v4()));
        archive::save(&path, &workspace).unwrap();
        let opened = open_workspace(&path, "Autor").unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(opened.1.as_deref(), Some(note.as_str()));
        assert_eq!(opened.0.note(&note).unwrap().body, "Contenido");
        assert_eq!(opened.0.folders.len(), 1);
    }
}
