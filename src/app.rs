use crate::{archive, model::Workspace};
use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, Sense, Stroke, Vec2};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

mod theme;
mod views;
mod widgets;
pub(crate) use theme::{accent, blend, canvas, dark, ink, muted, pill, soft};
use theme::{
    apply_theme, border, error_color, reduced_motion, set_reduced_motion, sidebar, COMPACT_WIDTH,
    HEADER_HEIGHT, SIDEBAR_WIDTH,
};
pub(crate) use widgets::{link_cursor, motion};

#[derive(Clone)]
enum Item {
    Note(String),
    Folder(String),
}
#[derive(Clone)]
struct DragNote {
    id: String,
    linked: bool,
}
#[derive(Clone)]
struct DropTarget {
    folder: Option<String>,
    linked: bool,
}
enum TreeAction {
    Select(Item),
    Delete(Item),
    NewNote(String),
    NewFolder(String),
    StartDrag(DragNote),
    LinkedFolder(Option<String>),
    Root,
}
pub struct NotesApp {
    workspace: Workspace,
    selected_note: Option<String>,
    selected_folder: Option<String>,
    current_path: Option<PathBuf>,
    file_stamp: Option<(u64, std::time::SystemTime)>,
    plain_format: crate::document::PlainFormat,
    search_query: String,
    dirty: bool,
    confirm_open: bool,
    confirm_close: bool,
    allow_close: bool,
    status: String,
    error: Option<String>,
    dark_mode: bool,
    reduced_motion: bool,
    settings_open: bool,
    licenses_open: bool,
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
        let reduced_motion = read_reduced_motion();
        set_reduced_motion(reduced_motion);
        crate::typography::install(&cc.egui_ctx);
        apply_theme(&cc.egui_ctx, dark_mode);
        crate::open_events::install(cc.egui_ctx.clone());
        let mut workspace = Workspace::new("Autor/a");
        let id = workspace.add_note("Bienvenido/a", None);
        if let Some(note) = workspace.note_mut(&id) {
            note.body = "# Tu espacio para escribir\n\nEscribe **negritas**, *cursivas* y `código` directamente en la página.\n\n> Tus notas se formatean mientras escribes.\n\n- [ ] Crea tu primera nota\n- [ ] Guarda tu cuaderno como .mdfz".to_owned();
        }
        let mut app = Self {
            workspace,
            selected_note: Some(id),
            selected_folder: None,
            current_path: None,
            file_stamp: None,
            plain_format: Default::default(),
            search_query: String::new(),
            dirty: false,
            confirm_open: false,
            confirm_close: false,
            allow_close: false,
            status: "Listo para escribir".to_owned(),
            error: None,
            dark_mode,
            reduced_motion,
            settings_open: false,
            licenses_open: false,
            delete_item: None,
            pending_path: None,
            caret: None,
            cursor_char: usize::MAX,
            caret_changed: 0.0,
            linked: None,
            dragging: None,
            hover_target: None,
            image_cache: Default::default(),
            linked_folder_parent: None,
            linked_folder_name: String::new(),
            title_hover: false,
            compact_library: false,
        };
        if let Some(path) = std::env::args_os().nth(1).map(PathBuf::from) {
            app.request_path(path);
        }
        #[cfg(feature = "ui-review")]
        app.configure_review();
        app
    }

    #[cfg(feature = "ui-review")]
    fn configure_review(&mut self) {
        let Ok(scene) = std::env::var("TM_NOTES_REVIEW_SCENE") else {
            return;
        };
        if scene == "prototype" {
            return;
        }
        let folder = self.workspace.add_folder("Proyecto", None);
        self.workspace.add_note("Ideas para mañana", Some(folder));
        self.workspace.add_note("Reunión semanal", None);
        if scene == "editor" {
            if let Some(note) = self
                .selected_note
                .clone()
                .and_then(|id| self.workspace.note_mut(&id))
            {
                note.body = r##"# Tu espacio para escribir

Escribe **negritas**, *cursivas* y `código` directamente en la página.

## Tareas

- [ ] Crea tu primera nota
- [x] Guarda tu cuaderno

> Tus notas se formatean mientras escribes.

```rust
fn main() {
    println!("Hola, mundo");
}
```"##
                    .to_owned();
            }
        }
        match scene.as_str() {
            "saved" => {
                self.current_path = Some(PathBuf::from("Cuaderno.mdfz"));
            }
            "dirty" => {
                self.dirty = true;
            }
            "search-empty" => {
                self.search_query = "sin coincidencias".into();
            }
            "search-match" => {
                self.search_query = "Ideas".into();
            }
            "empty" => {
                self.selected_note = None;
            }
            "settings" => {
                self.settings_open = true;
            }
            "dialog" => {
                self.confirm_close = true;
                self.dirty = true;
            }
            _ => {}
        }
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
            self.file_stamp = None;
            self.plain_format = Default::default();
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
        if let Some(path) = egui_file_dialog().pick_file() {
            self.load_path(path);
        }
    }
    fn request_path(&mut self, path: PathBuf) {
        if self.dirty {
            self.pending_path = Some(path);
            self.confirm_open = true;
        } else {
            self.load_path(path);
        }
    }
    fn load_path(&mut self, path: PathBuf) {
        match open_workspace(&path, &self.workspace.creator) {
            Ok((workspace, selected_note)) => {
                let plain_format = if is_plain_path(&path) {
                    match crate::document::read_plain(&path) {
                        Ok((_, format)) => format,
                        Err(error) => {
                            self.error = Some(error);
                            return;
                        }
                    }
                } else {
                    Default::default()
                };
                self.plain_format = plain_format;
                self.file_stamp = file_stamp(&path);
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
        if let Some(path) = self.pending_path.take() {
            self.load_path(path);
        } else {
            self.open_dialog();
        }
    }
    fn delete_selected(&mut self) {
        self.delete_item = self
            .selected_note
            .clone()
            .map(Item::Note)
            .or_else(|| self.selected_folder.clone().map(Item::Folder));
    }
    fn remove_item(&mut self, item: Item) {
        match item {
            Item::Note(id) => {
                self.workspace.notes.retain(|n| n.id != id);
                if self.selected_note.as_deref() == Some(&id) {
                    self.selected_note = None;
                }
            }
            Item::Folder(id) => {
                let ids = descendant_ids(&self.workspace, id);
                self.workspace
                    .notes
                    .retain(|n| !n.folder_id.as_ref().is_some_and(|p| ids.contains(p)));
                self.workspace.folders.retain(|f| !ids.contains(&f.id));
                if self
                    .selected_note
                    .as_deref()
                    .is_some_and(|n| self.workspace.note(n).is_none())
                {
                    self.selected_note = None;
                }
                if self
                    .selected_folder
                    .as_ref()
                    .is_some_and(|f| ids.contains(f))
                {
                    self.selected_folder = None;
                }
            }
        }
        self.detach_plain_file();
        self.dirty = true;
        self.status = "Elemento eliminado del cuaderno".to_owned();
    }
    fn save(&mut self) {
        let Some(path) = self.current_path.clone() else {
            self.save_as();
            return;
        };
        if !self.current_unchanged() {
            self.error = Some("El archivo cambió fuera de la aplicación. Usa Guardar como (Ctrl/⌘ + Mayús + S) para conservar tus cambios.".into());
            return;
        }
        if is_mdfz(&path) {
            match archive::save(&path, &self.workspace) {
                Ok(()) => self.saved(path),
                Err(error) => self.error = Some(error),
            }
        } else if is_mdiz(&path) {
            let Some(note) = self
                .selected_note
                .as_deref()
                .and_then(|id| self.workspace.note(id))
            else {
                self.error = Some("Selecciona un documento para guardar.".into());
                return;
            };
            match crate::document::save(&path, note) {
                Ok(()) => self.saved(path),
                Err(error) => self.error = Some(error),
            }
        } else {
            let Some(note) = self
                .selected_note
                .as_deref()
                .and_then(|id| self.workspace.note(id))
            else {
                self.error = Some("Selecciona una nota antes de guardar como texto.".into());
                return;
            };
            if !note.attachments.is_empty() {
                self.save_as();
                return;
            }
            match write_text(&path, &note.body, self.plain_format) {
                Ok(()) => self.saved(path),
                Err(error) => self.error = Some(error),
            }
        }
    }

    fn save_as(&mut self) {
        let dialog = rfd::FileDialog::new()
            .set_title("Guardar notas")
            .add_filter("Cuaderno T&M Notes", &["mdfz"])
            .add_filter("Markdown con imágenes", &["mdiz"])
            .add_filter("Markdown", &["md"])
            .add_filter("Texto", &["txt"])
            .set_file_name("Mis notas.mdfz");
        let Some(path) = dialog.save_file() else {
            return;
        };
        let path = with_default_extension(path, "mdfz");
        if is_mdfz(&path) {
            match archive::save(&path, &self.workspace) {
                Ok(()) => self.saved(path),
                Err(error) => self.error = Some(error),
            }
            return;
        }
        if !can_save_single(&self.workspace) {
            self.error = Some("Para guardar todas las notas y carpetas, elige un cuaderno .mdfz. Para un documento individual, usa Exportar .mdiz.".into());
            return;
        }
        let Some(note) = self
            .selected_note
            .as_deref()
            .and_then(|id| self.workspace.note(id))
        else {
            self.error = Some("Selecciona un documento para guardar.".into());
            return;
        };
        let extension = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let result = match extension.as_str() {
            "mdiz" => crate::document::save(&path, note),
            "md" | "markdown" | "txt" if note.attachments.is_empty() => {
                write_text(&path, &note.body, self.plain_format)
            }
            "md" | "markdown" | "txt" => Err("Usa .mdiz para conservar las imágenes.".into()),
            _ => Err("Elige un archivo .mdfz, .mdiz, .md o .txt.".into()),
        };
        match result {
            Ok(()) => self.saved(path),
            Err(error) => self.error = Some(error),
        }
    }

    fn saved(&mut self, path: PathBuf) {
        self.current_path = Some(path.clone());
        self.file_stamp = file_stamp(&path);
        if !is_plain_path(&path) {
            self.plain_format = Default::default();
        }
        self.dirty = false;
        self.error = None;
        self.status = format!("Guardado: {}", file_name(&path));
    }

    fn current_unchanged(&self) -> bool {
        match (&self.current_path, self.file_stamp) {
            (Some(path), Some(stamp)) => file_stamp(path) == Some(stamp),
            _ => true,
        }
    }

    fn link_notebook(&mut self, create: bool) {
        let path = if create {
            rfd::FileDialog::new()
                .set_title("Crear cuaderno de destino")
                .add_filter("Cuaderno T&M Notes", &["mdfz"])
                .set_file_name("Nuevo cuaderno.mdfz")
                .save_file()
                .map(|p| with_default_extension(p, "mdfz"))
        } else {
            rfd::FileDialog::new()
                .set_title("Vincular cuaderno")
                .add_filter("Cuaderno T&M Notes", &["mdfz"])
                .pick_file()
        };
        let Some(path) = path else {
            return;
        };
        if !is_mdfz(&path) {
            self.error = Some("Elige un cuaderno .mdfz.".into());
            return;
        }
        if self
            .current_path
            .as_ref()
            .is_some_and(|p| same_path(p, &path))
        {
            self.error = Some("Este cuaderno ya está abierto.".into());
            return;
        }
        let result = if create {
            if path.exists() {
                self.error = Some("Elige un nombre nuevo para el cuaderno.".into());
                return;
            }
            let workspace = Workspace::new(self.workspace.creator.clone());
            archive::save(&path, &workspace).map(|_| workspace)
        } else {
            archive::load(&path)
        };
        match result {
            Ok(workspace) => {
                self.status = format!("Cuaderno vinculado: {}", file_name(&path));
                self.linked = Some(crate::library::LinkedNotebook { path, workspace });
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn ensure_notebook(&mut self) -> bool {
        if self.current_path.as_deref().is_some_and(is_mdfz) {
            return true;
        }
        let Some(path) = rfd::FileDialog::new()
            .set_title("Guardar el cuaderno actual antes de mover")
            .add_filter("Cuaderno T&M Notes", &["mdfz"])
            .set_file_name("Mis notas.mdfz")
            .save_file()
        else {
            return false;
        };
        let path = with_default_extension(path, "mdfz");
        if !is_mdfz(&path) {
            self.error = Some("Elige un archivo .mdfz.".into());
            return false;
        }
        if self
            .linked
            .as_ref()
            .is_some_and(|linked| same_path(&linked.path, &path))
        {
            self.error = Some("El destino ya está vinculado. Elige otro archivo.".into());
            return false;
        }
        match archive::save(&path, &self.workspace) {
            Ok(()) => {
                self.saved(path);
                true
            }
            Err(error) => {
                self.error = Some(error);
                false
            }
        }
    }

    fn move_drop(&mut self, note: DragNote, target: DropTarget) {
        if note.linked == target.linked {
            if note.linked {
                if let Some(linked) = self.linked.as_mut() {
                    let mut next = match archive::load(&linked.path) {
                        Ok(w) => w,
                        Err(e) => {
                            self.error = Some(e);
                            return;
                        }
                    };
                    match next
                        .place_note(&note.id, target.folder)
                        .and_then(|_| archive::save(&linked.path, &next))
                    {
                        Ok(()) => {
                            linked.workspace = next;
                            self.status = "Documento movido.".into();
                        }
                        Err(e) => self.error = Some(e),
                    }
                }
            } else {
                match self.workspace.place_note(&note.id, target.folder) {
                    Ok(()) => {
                        self.dirty = true;
                        self.status = "Documento movido. Guarda el cuaderno.".into();
                    }
                    Err(e) => self.error = Some(e),
                }
            }
            return;
        }
        if !self.ensure_notebook() {
            return;
        }
        if !self.current_unchanged() {
            self.error = Some(
                "El cuaderno cambió fuera de la aplicación. Ábrelo de nuevo antes de mover notas."
                    .into(),
            );
            return;
        }
        let Some(path) = self.current_path.clone() else {
            return;
        };
        let Some(linked) = self.linked.as_mut() else {
            return;
        };
        if same_path(&path, &linked.path) {
            self.error = Some("Los cuadernos deben ser distintos.".into());
            return;
        }
        match crate::library::transfer(
            &path,
            &mut self.workspace,
            linked,
            &note.id,
            note.linked,
            target.folder,
        ) {
            Ok(()) => {
                if note.linked {
                    self.selected_note = Some(note.id.clone());
                    self.selected_folder = self
                        .workspace
                        .note(&note.id)
                        .and_then(|n| n.folder_id.clone());
                } else if self.selected_note.as_deref() == Some(&note.id) {
                    self.selected_note = None;
                }
                self.file_stamp = file_stamp(&path);
                self.dirty = false;
                self.status = "Documento trasladado entre cuadernos.".into();
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn import_drop(&mut self, paths: Vec<PathBuf>, target: Option<DropTarget>) {
        let target = target.unwrap_or(DropTarget {
            folder: self.selected_folder.clone(),
            linked: false,
        });
        if target.linked {
            let Some(linked) = self.linked.as_mut() else {
                return;
            };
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
        let Some(linked) = self.linked.as_mut() else {
            return;
        };
        let result = archive::load(&linked.path).and_then(|mut next| {
            if parent
                .as_ref()
                .is_some_and(|id| !next.folders.iter().any(|f| &f.id == id))
            {
                return Err("La carpeta superior ya no existe.".into());
            }
            next.add_folder(name, parent);
            archive::save(&linked.path, &next)?;
            linked.workspace = next;
            Ok(())
        });
        match result {
            Ok(()) => self.status = "Carpeta creada en el cuaderno vinculado.".into(),
            Err(e) => self.error = Some(e),
        }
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
}
impl eframe::App for NotesApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) && self.dirty && !self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.confirm_close = true;
        }
        if let Some(path) = crate::open_events::take() {
            self.request_path(path);
        }
        if !self.settings_open
            && !self.confirm_open
            && !self.confirm_close
            && self.delete_item.is_none()
            && self.error.is_none()
            && !self.licenses_open
        {
            let shortcut = ctx.input_mut(|i| {
                if i.consume_key(
                    egui::Modifiers {
                        shift: true,
                        ..egui::Modifiers::COMMAND
                    },
                    egui::Key::S,
                ) {
                    Some(3)
                } else if i.consume_key(egui::Modifiers::COMMAND, egui::Key::S) {
                    Some(0)
                } else if i.consume_key(egui::Modifiers::COMMAND, egui::Key::O) {
                    Some(1)
                } else if i.consume_key(egui::Modifiers::COMMAND, egui::Key::N) {
                    Some(2)
                } else {
                    None
                }
            });
            match shortcut {
                Some(0) => self.save(),
                Some(1) => self.request_open(),
                Some(2) => self.new_note(),
                Some(3) => self.save_as(),
                _ => {}
            }
        }
        if !self.settings_open
            && !self.confirm_open
            && !self.confirm_close
            && self.delete_item.is_none()
            && self.error.is_none()
            && !self.licenses_open
            && !ctx.wants_keyboard_input()
            && ctx.input(|i| i.key_pressed(egui::Key::Delete))
        {
            self.delete_selected();
        }
        self.show_toolbar(ctx);
        self.show_sidebar(ctx);
        if ctx.input(|i| i.pointer.any_released()) {
            if let Some(note) = self.dragging.take() {
                if let Some(target) = self.hover_target.clone() {
                    self.move_drop(note, target);
                }
            }
        }
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped.is_empty() {
            self.import_drop(dropped, self.hover_target.clone());
        }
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
    let root =
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let root = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    root.map(|p| p.join("tm-notes").join("appearance"))
}
fn read_reduced_motion() -> bool {
    settings_path()
        .and_then(|p| std::fs::read_to_string(p.with_file_name("reduced-motion")).ok())
        .is_some_and(|s| s.trim() == "true")
}
fn write_reduced_motion(value: bool) {
    if let Some(path) = settings_path().map(|p| p.with_file_name("reduced-motion")) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, if value { "true" } else { "false" });
    }
}
fn read_dark_mode() -> bool {
    settings_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|s| s.trim() == "dark")
        .unwrap_or(true)
}
fn write_dark_mode(dark_mode: bool) {
    if let Some(path) = settings_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, if dark_mode { "dark" } else { "light" });
    }
}
fn egui_file_dialog() -> rfd::FileDialog {
    rfd::FileDialog::new().set_title("Abrir notas").add_filter(
        "Notas y cuadernos",
        &["mdfz", "mdiz", "md", "markdown", "txt"],
    )
}

fn open_workspace(path: &Path, creator: &str) -> Result<(Workspace, Option<String>), String> {
    if is_mdfz(path) {
        let workspace = archive::load(path)?;
        let selected = workspace.notes.first().map(|note| note.id.clone());
        return Ok((workspace, selected));
    }
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let mut workspace = Workspace::new(creator.to_owned());
    if extension == "mdiz" || extension == "md" || extension == "markdown" {
        let note = if extension == "mdiz" {
            crate::document::load(path)?
        } else {
            crate::document::import_markdown(path)?
        };
        let id = note.id.clone();
        workspace.notes.push(note);
        return Ok((workspace, Some(id)));
    }
    let (body, _) = crate::document::read_plain(path)?;
    let title = path
        .file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or("Nueva nota")
        .to_owned();
    let id = workspace.add_note(title, None);
    workspace.note_mut(&id).unwrap().body = body;
    Ok((workspace, Some(id)))
}

fn can_save_single(workspace: &Workspace) -> bool {
    workspace.notes.len() == 1 && workspace.folders.is_empty()
}

fn file_stamp(path: &Path) -> Option<(u64, std::time::SystemTime)> {
    let metadata = std::fs::metadata(path).ok()?;
    Some((metadata.len(), metadata.modified().ok()?))
}

fn is_plain_path(path: &Path) -> bool {
    path.extension().and_then(|s| s.to_str()).is_some_and(|s| {
        ["md", "markdown", "txt"]
            .iter()
            .any(|ext| s.eq_ignore_ascii_case(ext))
    })
}

fn write_text(path: &Path, body: &str, format: crate::document::PlainFormat) -> Result<(), String> {
    let encoded = format.encode(body);
    crate::document::write_atomic(path, |temp| {
        std::fs::write(temp, encoded).map_err(|e| format!("No se pudo guardar el archivo: {e}"))
    })
}

fn same_path(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}
fn is_mdiz(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("mdiz"))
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
            if folder.parent_id.as_ref().is_some_and(|p| ids.contains(p)) {
                ids.insert(folder.id.clone());
            }
        }
        if ids.len() == before {
            return ids;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_stamp_detects_external_changes() {
        let path = std::env::temp_dir().join(format!("tm-notes-stamp-{}.md", uuid::Uuid::new_v4()));
        assert!(file_stamp(&path).is_none());
        std::fs::write(&path, "uno").unwrap();
        let original = file_stamp(&path).unwrap();
        std::fs::write(&path, "dos palabras").unwrap();
        assert_ne!(file_stamp(&path), Some(original));
        std::fs::remove_file(&path).unwrap();
        assert!(file_stamp(&path).is_none());
    }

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
        let visible = widgets::matching_folders(&workspace, "aguja");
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
        let path =
            std::env::temp_dir().join(format!("tm-notes-test-{}.mdfz", uuid::Uuid::new_v4()));
        archive::save(&path, &workspace).unwrap();
        let opened = open_workspace(&path, "Autor").unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(opened.1.as_deref(), Some(note.as_str()));
        assert_eq!(opened.0.note(&note).unwrap().body, "Contenido");
        assert_eq!(opened.0.folders.len(), 1);
    }
}
