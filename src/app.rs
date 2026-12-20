use crate::{archive, model::Workspace};
use eframe::egui::{self, Align, Color32, FontFamily, FontId, Layout, RichText, Sense, Stroke, Vec2};
use std::{cell::Cell, collections::HashSet, path::{Path, PathBuf}};

thread_local! { static DARK: Cell<bool> = const { Cell::new(false) }; }
pub(crate) fn dark() -> bool { DARK.with(Cell::get) }
pub(crate) fn ink() -> Color32 { if dark() { Color32::from_rgb(239, 230, 210) } else { Color32::from_rgb(17, 17, 17) } }
pub(crate) fn muted() -> Color32 { if dark() { Color32::from_rgb(154, 140, 114) } else { Color32::from_rgb(107, 93, 68) } }
pub(crate) fn accent() -> Color32 { if dark() { Color32::from_rgb(201, 162, 115) } else { Color32::from_rgb(90, 61, 36) } }
pub(crate) fn canvas() -> Color32 { if dark() { Color32::from_rgb(28, 24, 18) } else { Color32::from_rgb(234, 223, 198) } }
pub(crate) fn paper() -> Color32 { if dark() { Color32::from_rgb(38, 33, 26) } else { Color32::from_rgb(243, 234, 211) } }
fn sidebar() -> Color32 { if dark() { Color32::from_rgb(21, 18, 13) } else { Color32::from_rgb(224, 211, 180) } }
fn border() -> Color32 { if dark() { Color32::from_rgb(58, 51, 38) } else { Color32::from_rgb(205, 191, 155) } }
pub(crate) fn soft() -> Color32 { if dark() { Color32::from_rgb(59, 47, 33) } else { Color32::from_rgb(226, 211, 178) } }
fn error_color() -> Color32 { if dark() { Color32::from_rgb(255, 155, 143) } else { Color32::from_rgb(159, 54, 39) } }
fn apply_theme(ctx: &egui::Context, is_dark: bool) {
    DARK.with(|v| v.set(is_dark));
    let mut style = (*ctx.style()).clone();
    style.override_font_id = Some(crate::markdown::ui_font(15.0));
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.visuals = if is_dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    style.visuals.panel_fill = canvas();
    style.visuals.window_fill = paper();
    style.visuals.override_text_color = Some(ink());
    style.visuals.selection.bg_fill = accent().gamma_multiply(0.45);
    style.visuals.widgets.inactive.bg_fill = soft();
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
            search_query: String::new(), dirty: false, confirm_open: false,
            status: "Listo para escribir".to_owned(), error: None,
            dark_mode, settings_open: false, delete_item: None, pending_path: None,
            caret: None, cursor_char: 0, caret_changed: 0.0,
            linked: None, dragging: None, hover_target: None, image_cache: Default::default(),
            linked_folder_parent: None, linked_folder_name: String::new(),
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
                self.error = Some("Para conservar las imágenes, exporta como .mdiz o guarda el cuaderno.".into()); return;
            }
            match std::fs::write(&path, &note.body) {
                Ok(()) => self.saved(path),
                Err(error) => self.error = Some(format!("No se pudo guardar el archivo: {error}")),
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
        let Some(note) = self.selected_note.as_deref().and_then(|id| self.workspace.note(id)) else {
            self.error = Some("Selecciona un documento para exportar.".into()); return;
        };
        let result = if is_mdiz(&path) { crate::document::save(&path, note) }
            else if !note.attachments.is_empty() { Err("Usa .mdiz para conservar las imágenes.".into()) }
            else { std::fs::write(&path, &note.body).map_err(|e| e.to_string()) };
        match result { Ok(()) => self.exported(path), Err(error) => self.error = Some(error) }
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
        self.cursor_char = 0;
        self.selected_folder = self
            .workspace
            .note(&id)
            .and_then(|note| note.folder_id.clone());
        self.selected_note = Some(id);
    }

    fn show_toolbar(&mut self, ctx: &egui::Context) {
        let mut action = None;
        egui::TopBottomPanel::top("toolbar").frame(
            egui::Frame::new().fill(paper()).inner_margin(egui::Margin::symmetric(22, 12))
        ).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("T&M").font(crate::markdown::display_font(24.0)).color(accent()));
                ui.label(RichText::new("NOTES").size(12.0).strong().color(ink()));
                ui.add_space(12.0);
                ui.label(RichText::new(self.current_path.as_deref().map(file_name).unwrap_or("Cuaderno sin guardar")).size(13.0).color(muted()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if action_button(ui, Icon::Settings, "Ajustes", false) { action = Some(4); }
                    if action_button(ui, Icon::Save, "Guardar", true) { action = Some(0); }
                    if action_button(ui, Icon::Open, "Abrir", false) { action = Some(1); }
                    if action_button(ui, Icon::Folder, "Carpeta", false) { action = Some(2); }
                    if action_button(ui, Icon::Plus, "Nueva nota", false) { action = Some(3); }
                });
            });
        });
        match action {
            Some(0) => self.save(), Some(1) => self.request_open(),
            Some(2) => self.new_folder(), Some(3) => self.new_note(),
            Some(4) => self.settings_open = true, _ => {}
        }
    }
    fn show_sidebar(&mut self, ctx: &egui::Context) {
        let mut action = None;
        let mut target = None;
        let mut link_action = None;
        let dragging = self.dragging.is_some();
        egui::SidePanel::left("sidebar").exact_width(272.0).resizable(false).frame(
            egui::Frame::default().fill(sidebar()).stroke(Stroke::new(1.0, border())).inner_margin(egui::Margin::symmetric(18, 18))
        ).show(ctx, |ui| {
            ui.label(RichText::new("BIBLIOTECA").size(11.0).strong().color(muted()));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                icon(ui, Icon::Search, muted());
                ui.add(egui::TextEdit::singleline(&mut self.search_query).hint_text("Buscar notas"));
            });
            ui.add_space(10.0);
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(RichText::new("CUADERNO ACTUAL").size(11.0).strong().color(muted()));
                let root = ui.add_sized([ui.available_width(), 26.0],
                    egui::Label::new(RichText::new("Raíz del cuaderno").color(accent())).sense(Sense::click()));
                drop_zone(ui, &root, &mut target, DropTarget { folder: None, linked: false }, dragging);
                if root.clicked() { action = Some(TreeAction::Root); }
                render_tree(ui, &self.workspace, None, &self.search_query,
                    self.selected_note.as_deref(), false, 0, &mut action, &mut target, dragging);
                ui.add_space(12.0);
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("Vincular…").clicked() { link_action = Some(false); }
                    if ui.small_button("Nuevo destino…").clicked() { link_action = Some(true); }
                });
                if let Some(linked) = self.linked.as_ref() {
                    ui.push_id("linked-notebook", |ui| {
                        ui.label(RichText::new(file_name(&linked.path)).strong().color(accent()));
                        ui.horizontal(|ui| {
                            if ui.small_button("+ Carpeta").clicked() { action = Some(TreeAction::LinkedFolder(None)); }
                        });
                        let root = ui.add_sized([ui.available_width(), 26.0],
                            egui::Label::new(RichText::new("Raíz del destino").color(accent())).sense(Sense::hover()));
                        drop_zone(ui, &root, &mut target, DropTarget { folder: None, linked: true }, dragging);
                        render_tree(ui, &linked.workspace, None, "", None, true, 0, &mut action, &mut target, dragging);
                    });
                }
                ui.add_space(6.0);
                ui.label(RichText::new("Arrastra documentos a una carpeta o cuaderno.").size(11.0).color(muted()));
            });
            if self.selected_note.is_none() {
                if let Some(id) = self.selected_folder.as_deref() {
                    if let Some(folder) = self.workspace.folder_mut(id) {
                        ui.label(RichText::new("CARPETA SELECCIONADA").size(10.0).strong().color(muted()));
                        if ui.text_edit_singleline(&mut folder.name).changed() { self.dirty = true; }
                    }
                }
            }
            ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                ui.label(RichText::new(if self.dirty { "Cambios sin guardar" } else { "Todo guardado" }).size(12.0).color(muted()));
            });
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
        egui::CentralPanel::default().frame(egui::Frame::new().fill(canvas())
            .inner_margin(egui::Margin::symmetric(26, 18))).show(ctx, |ui| {
            let selected = self.selected_note.clone();
            let sheet_height = (ui.available_height() - 38.0).max(140.0);
            egui::Frame::new().fill(paper()).stroke(Stroke::new(1.0, border()))
                .corner_radius(18).inner_margin(egui::Margin::symmetric(34, 24)).show(ui, |ui| {
                ui.set_min_height((sheet_height - 48.0).max(90.0));
                ui.set_min_width((ui.available_width()).max(1.0));
                if let Some(id) = selected.as_deref() {
                    let editable_title = self.current_path.as_deref().is_none_or(|p| is_mdfz(p) || is_mdiz(p));
                    let mut changed = false;
                    if let Some(note) = self.workspace.note_mut(id) {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(if self.current_path.as_deref().is_some_and(is_mdfz) { "CUADERNO MDFZ" } else if self.current_path.as_deref().is_some_and(is_mdiz) { "MARKDOWN MDIZ" } else { "DOCUMENTO" })
                                .font(crate::markdown::ui_font(12.0)).color(accent()));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let words = note.body.split_whitespace().count();
                                ui.label(RichText::new(if words == 1 { "1 palabra".to_owned() } else { format!("{words} palabras") })
                                    .font(crate::markdown::ui_font(13.0)).color(muted()));
                            });
                        });
                        ui.add_space(12.0);
                        if editable_title {
                            changed |= ui.add(egui::TextEdit::singleline(&mut note.title)
                                .font(crate::markdown::display_font(38.0)).text_color(ink())
                                .hint_text("Sin título").desired_width(f32::INFINITY).frame(false)).changed();
                        } else {
                            ui.label(RichText::new(&note.title).font(crate::markdown::display_font(38.0)).color(ink()));
                        }
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button("Adjuntar imagen…").clicked() {
                                if let Some(path) = rfd::FileDialog::new().add_filter("Imágenes PNG y JPEG", &["png", "jpg", "jpeg"]).pick_file() {
                                    match crate::document::attach_image(note, &path) {
                                        Ok(()) => changed = true,
                                        Err(error) => self.error = Some(error),
                                    }
                                }
                            }
                            if ui.small_button("Exportar .mdiz…").clicked() {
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
                        ui.add_space(8.0);
                        let cursor_char = self.cursor_char;
                        let mut layouter = |ui: &egui::Ui, text: &str, width: f32| {
                            let job = crate::markdown::layout(text, width, cursor_char);
                            ui.fonts(|fonts| fonts.layout_job(job))
                        };
                        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                            let code_layer = ui.painter().add(egui::Shape::Noop);
                            let output = ui.scope(|ui| {
                                ui.visuals_mut().text_cursor.stroke = Stroke::NONE;
                                egui::TextEdit::multiline(&mut note.body).id_salt(("paper-editor", id))
                                    .font(crate::markdown::body_font(21.0)).text_color(ink())
                                    .hint_text("Empieza a escribir…").desired_width(f32::INFINITY)
                                    .desired_rows(12).frame(false).layouter(&mut layouter).show(ui)
                            }).inner;
                            ui.painter().set(code_layer, egui::Shape::Vec(crate::markdown::code_shapes(
                                &output.galley, output.galley_pos, output.text_clip_rect, output.response.rect.width())));
                            let code_cursor = if output.response.has_focus() {
                                output.cursor_range.map_or(usize::MAX, |range| range.primary.ccursor.index)
                            } else { usize::MAX };
                            crate::markdown::code_controls(ui, &output.galley, output.galley_pos,
                                output.text_clip_rect, output.response.rect.width(), output.response.id, code_cursor);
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
                                    } else { self.caret = None; }
                                }
                            } else { self.caret = None; }
                            for image in &note.attachments {
                                if !note.body.contains(&format!("]({})", image.path)) { continue; }
                                let texture = self.image_cache.entry(image.path.clone()).or_insert_with(|| {
                                    crate::document::preview(image).map(|data| ui.ctx().load_texture(
                                        &image.path, data, egui::TextureOptions::LINEAR))
                                });
                                if let Some(texture) = texture.as_ref() {
                                    let size = texture.size_vec2();
                                    let scale = (480.0 / size.x).min(320.0 / size.y).min(1.0);
                                    ui.add_space(8.0);
                                    ui.image((texture.id(), size * scale));
                                } else {
                                    ui.label(RichText::new("Imagen no disponible").color(muted()));
                                }
                            }
                        });
                    }
                    if changed { self.dirty = true; }
                } else { self.empty_state(ui); }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if self.current_path.as_deref().is_none_or(is_mdfz) {
                    ui.label(RichText::new("CREADOR").font(crate::markdown::ui_font(12.0)).color(muted()));
                    if ui.add(egui::TextEdit::singleline(&mut self.workspace.creator).desired_width(150.0).frame(false)).changed() {
                        self.dirty = true;
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(&self.status).font(crate::markdown::ui_font(12.0)).color(muted()));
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
        if let Some(path) = crate::open_events::take() { self.request_path(path); }
        if !self.settings_open && !self.confirm_open && self.delete_item.is_none()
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
    settings_path().and_then(|p| std::fs::read_to_string(p).ok()).is_some_and(|s| s.trim() == "dark")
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
    for folder in workspace.folders.iter().filter(|f| f.parent_id.as_deref() == parent) {
        let id = folder.id.clone();
        let header = egui::CollapsingHeader::new(RichText::new(&folder.name).size(14.0).color(ink()))
            .id_salt(format!("folder-{linked}-{id}")).default_open(true).show(ui, |ui| {
                render_tree(ui, workspace, Some(&id), query, selected_note, linked, depth + 1, action, target, dragging);
            });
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
            let amount = ui.ctx().animate_bool(id.with("selected"), selected);
            let fill = blend(paper(), soft(), amount);
            let title = if note.title.trim().is_empty() { "Sin título" } else { &note.title };
            let response = ui.add(egui::Button::new(RichText::new(title).size(14.0).color(ink()))
                .fill(fill).corner_radius(8).sense(Sense::click_and_drag()));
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
fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let a = a.to_array(); let b = b.to_array(); let t = t.clamp(0.0, 1.0);
    let c = |i: usize| (a[i] as f32 * (1.0-t) + b[i] as f32*t).round() as u8;
    Color32::from_rgba_unmultiplied(c(0), c(1), c(2), c(3))
}
fn menu_entry(ui: &mut egui::Ui, glyph: Icon, label: &str) -> bool {
    let clicked = action_button(ui, glyph, label, false);
    if clicked { ui.close_menu(); }
    clicked
}
fn action_button(ui: &mut egui::Ui, glyph: Icon, label: &str, primary: bool) -> bool {
    let label_width = ui.fonts(|fonts| fonts.layout_no_wrap(label.to_owned(), crate::markdown::ui_font(15.0), ink()).size().x);
    let width = label_width + 48.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 38.0), Sense::click());
    let hover = ui.ctx().animate_bool(response.id.with("hover"), response.hovered());
    let fill = if primary { blend(accent(), accent().gamma_multiply(0.85), hover) }
        else { blend(Color32::TRANSPARENT, soft(), hover) };
    let radius = egui::CornerRadius::same(18);
    ui.painter().rect_filled(rect, radius, fill);
    if !primary && hover > 0.01 {
        ui.painter().rect_stroke(rect, radius, Stroke::new(hover, border()), egui::StrokeKind::Inside);
    }
    let color = if primary { if dark() { canvas() } else { paper() } } else { ink() };
    let icon_center = rect.left_center() + Vec2::new(17.0, 0.0);
    paint_icon(ui, glyph, icon_center - Vec2::splat(7.0), color);
    ui.painter().text(
        rect.left_center() + Vec2::new(34.0, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        crate::markdown::ui_font(15.0),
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
        Icon::Settings => {
            let center = origin + Vec2::splat(7.0);
            let mut points = Vec::with_capacity(32);
            for tooth in 0..8 {
                for (offset, radius) in [(0.0_f32, 5.2_f32), (0.22, 7.0), (0.55, 7.0), (0.78, 5.2)] {
                    let angle = (tooth as f32 + offset) * std::f32::consts::TAU / 8.0;
                    points.push(center + Vec2::angled(angle) * radius);
                }
            }
            for i in 0..points.len() {
                painter.line_segment([points[i], points[(i + 1) % points.len()]], Stroke::new(1.35, color));
            }
            painter.circle_stroke(center, 2.25, Stroke::new(1.35, color));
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
