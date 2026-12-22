use crate::{archive, document, model::Workspace};
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct LinkedNotebook {
    pub path: PathBuf,
    pub workspace: Workspace,
}

pub fn import_files(
    workspace: &mut Workspace,
    paths: &[PathBuf],
    folder: Option<String>,
) -> Result<usize, String> {
    if folder
        .as_ref()
        .is_some_and(|id| !workspace.folders.iter().any(|f| &f.id == id))
    {
        return Err("La carpeta de destino no existe.".into());
    }
    let mut notes = Vec::new();
    for path in paths {
        let extension = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let mut note = match extension.as_str() {
            "md" | "markdown" => document::import_markdown(path)?,
            "mdiz" => document::load(path)?,
            _ => return Err(format!("Formato no compatible: {}", path.display())),
        };
        note.folder_id = folder.clone();
        notes.push(note);
    }
    let count = notes.len();
    workspace.notes.extend(notes);
    Ok(count)
}

// Save the receiving notebook first. If saving the sender fails, restore the receiver.
pub fn transfer(
    current_path: &Path,
    current: &mut Workspace,
    linked: &mut LinkedNotebook,
    id: &str,
    from_linked: bool,
    folder: Option<String>,
) -> Result<(), String> {
    linked.workspace = archive::load(&linked.path)?;
    let mut next_current = current.clone();
    let mut next_linked = linked.workspace.clone();
    if from_linked {
        next_linked.move_note_to(id, &mut next_current, folder)?;
        archive::save(current_path, &next_current)?;
        if let Err(error) = archive::save(&linked.path, &next_linked) {
            let rollback = archive::save(current_path, current);
            return Err(format!(
                "No se pudo completar el traslado: {error}.{}",
                if rollback.is_err() {
                    " Puede quedar una copia en el destino."
                } else {
                    ""
                }
            ));
        }
    } else {
        next_current.move_note_to(id, &mut next_linked, folder)?;
        archive::save(&linked.path, &next_linked)?;
        if let Err(error) = archive::save(current_path, &next_current) {
            let rollback = archive::save(&linked.path, &linked.workspace);
            return Err(format!(
                "No se pudo completar el traslado: {error}.{}",
                if rollback.is_err() {
                    " Puede quedar una copia en el destino."
                } else {
                    ""
                }
            ));
        }
    }
    *current = next_current;
    linked.workspace = next_linked;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn move_preserves_note_and_rejects_missing_folder() {
        let mut a = Workspace::new("A");
        let mut b = Workspace::new("B");
        let id = a.add_note("Documento", None);
        a.note_mut(&id).unwrap().body = "Texto".into();
        assert!(a.move_note_to(&id, &mut b, Some("missing".into())).is_err());
        assert!(a.note(&id).is_some());
        let folder = b.add_folder("Destino", None);
        a.move_note_to(&id, &mut b, Some(folder.clone())).unwrap();
        assert!(a.note(&id).is_none());
        assert_eq!(
            b.note(&id).unwrap().folder_id.as_deref(),
            Some(folder.as_str())
        );
        assert_eq!(b.note(&id).unwrap().body, "Texto");
    }
}
