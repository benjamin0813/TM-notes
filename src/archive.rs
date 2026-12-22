use crate::{
    document,
    model::{Attachment, Folder, Note, Workspace, FORMAT_VERSION},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{Read, Write},
    path::Path,
};
use uuid::Uuid;
use zip::{write::FileOptions, CompressionMethod, ZipArchive, ZipWriter};

const MANIFEST_PATH: &str = "manifest.json";
const MAX_MANIFEST_BYTES: u64 = 4 * 1024 * 1024;
const MAX_NOTE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 128 * 1024 * 1024;
const MAX_ITEMS: usize = 2_000;

#[derive(Serialize, Deserialize)]
struct Manifest {
    format: String,
    format_version: u32,
    creator: String,
    folders: Vec<Folder>,
    notes: Vec<NoteEntry>,
}

#[derive(Serialize, Deserialize)]
struct NoteEntry {
    id: String,
    title: String,
    folder_id: Option<String>,
    path: String,
    #[serde(default)]
    attachments: Vec<String>,
}

pub fn save(path: &Path, workspace: &Workspace) -> Result<(), String> {
    document::write_atomic(path, |temp| write_workspace(temp, workspace))
}

fn write_workspace(path: &Path, workspace: &Workspace) -> Result<(), String> {
    validate_workspace(workspace)?;

    let file =
        File::create(path).map_err(|error| format!("No se pudo crear el archivo: {error}"))?;
    let mut zip = ZipWriter::new(file);
    let options = FileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(9));

    let manifest = Manifest {
        format: "T&M MDFZ".to_owned(),
        format_version: FORMAT_VERSION,
        creator: workspace.creator.clone(),
        folders: workspace.folders.clone(),
        notes: workspace
            .notes
            .iter()
            .map(|note| {
                Ok(NoteEntry {
                    id: note.id.clone(),
                    title: note.title.clone(),
                    folder_id: note.folder_id.clone(),
                    path: note_path(&workspace.folders, &note.id, note.folder_id.as_deref())?,
                    attachments: note.attachments.iter().map(|a| a.path.clone()).collect(),
                })
            })
            .collect::<Result<Vec<_>, String>>()?,
    };
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)
        .map_err(|error| format!("No se pudo serializar el índice MDFZ: {error}"))?;
    if manifest_bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err("El índice MDFZ excede el tamaño permitido.".to_owned());
    }
    zip.start_file(MANIFEST_PATH, options)
        .map_err(|error| format!("No se pudo escribir el índice MDFZ: {error}"))?;
    zip.write_all(&manifest_bytes)
        .map_err(|error| format!("No se pudo guardar el índice MDFZ: {error}"))?;

    for note in &workspace.notes {
        let path = note_path(&workspace.folders, &note.id, note.folder_id.as_deref())?;
        zip.start_file(path, options)
            .map_err(|error| format!("No se pudo guardar la nota «{}»: {error}", note.title))?;
        zip.write_all(note.body.as_bytes())
            .map_err(|error| format!("No se pudo guardar la nota «{}»: {error}", note.title))?;
        for image in &note.attachments {
            let entry = asset_path(&note.id, &image.path)?;
            zip.start_file(entry, options).map_err(|e| e.to_string())?;
            zip.write_all(&image.data).map_err(|e| e.to_string())?;
        }
    }

    zip.finish()
        .map_err(|error| format!("No se pudo finalizar el archivo MDFZ: {error}"))?;
    Ok(())
}

pub fn load(path: &Path) -> Result<Workspace, String> {
    let file = File::open(path).map_err(|error| format!("No se pudo abrir el archivo: {error}"))?;
    let mut zip = ZipArchive::new(file)
        .map_err(|error| format!("El archivo no es un ZIP MDFZ válido: {error}"))?;

    if zip.len() > MAX_ITEMS * 2 + 1 {
        return Err("El archivo contiene demasiados elementos.".to_owned());
    }

    let manifest_bytes = read_entry(&mut zip, MANIFEST_PATH, MAX_MANIFEST_BYTES)?;
    let manifest: Manifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|error| format!("El índice MDFZ no es válido: {error}"))?;

    if manifest.format != "T&M MDFZ" {
        return Err("El archivo no identifica el formato T&M MDFZ.".to_owned());
    }
    if !matches!(manifest.format_version, 1 | FORMAT_VERSION) {
        return Err(format!(
            "Versión MDFZ no compatible: {}.",
            manifest.format_version
        ));
    }
    if manifest.notes.len() + manifest.folders.len() > MAX_ITEMS {
        return Err("El archivo contiene demasiadas notas o carpetas.".to_owned());
    }

    let mut workspace = Workspace {
        format_version: FORMAT_VERSION,
        creator: manifest.creator,
        folders: manifest.folders,
        notes: Vec::with_capacity(manifest.notes.len()),
    };
    validate_folders(&workspace.folders)?;
    let mut total_bytes = 0u64;

    for entry in manifest.notes {
        let id = canonical_id(&entry.id)?;
        let expected_path = note_path(&workspace.folders, &id, entry.folder_id.as_deref())?;
        if entry.path != expected_path {
            return Err(
                "La ruta de una nota no coincide con la estructura de carpetas.".to_owned(),
            );
        }
        let body_bytes = read_entry(&mut zip, &expected_path, MAX_NOTE_BYTES)?;
        total_bytes = total_bytes.saturating_add(body_bytes.len() as u64);
        if total_bytes > MAX_TOTAL_BYTES {
            return Err("El contenido descomprimido excede el límite permitido.".to_owned());
        }
        let body = String::from_utf8(body_bytes)
            .map_err(|_| format!("La nota «{}» no contiene texto UTF-8 válido.", entry.title))?;
        let mut attachments = Vec::new();
        for image_path in entry.attachments {
            let asset = asset_path(&id, &image_path)?;
            let data = read_entry(&mut zip, &asset, document::MAX_IMAGE_BYTES)?;
            total_bytes = total_bytes.saturating_add(data.len() as u64);
            if total_bytes > MAX_TOTAL_BYTES {
                return Err("El cuaderno excede el tamaño permitido.".into());
            }
            attachments.push(Attachment {
                path: image_path,
                data,
            });
        }
        workspace.notes.push(Note {
            id,
            title: entry.title,
            folder_id: entry.folder_id,
            body,
            attachments,
        });
    }

    validate_workspace(&workspace)?;
    Ok(workspace)
}

fn read_entry(zip: &mut ZipArchive<File>, name: &str, max_bytes: u64) -> Result<Vec<u8>, String> {
    let entry = zip
        .by_name(name)
        .map_err(|error| format!("Falta el elemento «{name}»: {error}"))?;
    if entry.size() > max_bytes {
        return Err(format!("El elemento «{name}» excede el tamaño permitido."));
    }
    let mut bytes = Vec::with_capacity(entry.size() as usize);
    entry
        .take(max_bytes + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("No se pudo leer «{name}»: {error}"))?;
    if bytes.len() as u64 > max_bytes {
        return Err(format!("El elemento «{name}» excede el tamaño permitido."));
    }
    Ok(bytes)
}

fn validate_workspace(workspace: &Workspace) -> Result<(), String> {
    if workspace.format_version != FORMAT_VERSION {
        return Err("La versión del cuaderno no es compatible.".to_owned());
    }
    if workspace.notes.len() + workspace.folders.len() > MAX_ITEMS {
        return Err("El cuaderno contiene demasiadas notas o carpetas.".to_owned());
    }

    if workspace
        .notes
        .iter()
        .map(|n| n.attachments.len())
        .sum::<usize>()
        > MAX_ITEMS
    {
        return Err("Demasiadas imágenes en el cuaderno.".into());
    }
    validate_folders(&workspace.folders)?;
    let folder_ids: HashSet<String> = workspace
        .folders
        .iter()
        .map(|folder| canonical_id(&folder.id))
        .collect::<Result<_, _>>()?;
    let mut note_ids = HashSet::new();
    let mut total_bytes = 0u64;
    for note in &workspace.notes {
        let id = canonical_id(&note.id)?;
        if id != note.id {
            return Err("El archivo contiene un identificador de nota no canónico.".to_owned());
        }
        if !note_ids.insert(id) {
            return Err("Hay identificadores de nota duplicados.".to_owned());
        }
        if note.body.len() as u64 > MAX_NOTE_BYTES {
            return Err(format!(
                "La nota «{}» excede el tamaño permitido.",
                note.title
            ));
        }
        total_bytes = total_bytes.saturating_add(note.body.len() as u64);
        total_bytes = total_bytes.saturating_add(document::validate_images(&note.attachments)?);
        if total_bytes > MAX_TOTAL_BYTES {
            return Err("El contenido excede el tamaño total permitido.".to_owned());
        }
        if let Some(folder_id) = &note.folder_id {
            let canonical_folder_id = canonical_id(folder_id)?;
            if canonical_folder_id != *folder_id {
                return Err("El archivo contiene una referencia de carpeta no canónica.".to_owned());
            }
            if !folder_ids.contains(&canonical_folder_id) {
                return Err(format!(
                    "La nota «{}» pertenece a una carpeta inexistente.",
                    note.title
                ));
            }
        }
    }
    Ok(())
}

fn validate_folders(folders: &[Folder]) -> Result<(), String> {
    let mut folder_ids = HashSet::new();
    let mut folder_parents = HashMap::new();
    for folder in folders {
        let id = canonical_id(&folder.id)?;
        if id != folder.id {
            return Err("El archivo contiene un identificador de carpeta no canónico.".to_owned());
        }
        if !folder_ids.insert(id) {
            return Err("Hay identificadores de carpeta duplicados.".to_owned());
        }
    }
    for folder in folders {
        let id = canonical_id(&folder.id)?;
        let parent_id = folder.parent_id.as_deref().map(canonical_id).transpose()?;
        if parent_id
            .as_deref()
            .zip(folder.parent_id.as_deref())
            .is_some_and(|(canonical, original)| canonical != original)
        {
            return Err("El archivo contiene una referencia de carpeta no canónica.".to_owned());
        }
        if let Some(parent_id) = &parent_id {
            if !folder_ids.contains(parent_id) {
                return Err(format!(
                    "La carpeta «{}» tiene una carpeta superior inexistente.",
                    folder.name
                ));
            }
        }
        folder_parents.insert(id, parent_id);
    }
    for folder in folders {
        let mut visited = HashSet::new();
        let mut current = Some(canonical_id(&folder.id)?);
        while let Some(id) = current {
            if !visited.insert(id.clone()) {
                return Err("La estructura de carpetas contiene un ciclo.".to_owned());
            }
            current = folder_parents.get(&id).cloned().flatten();
        }
    }
    Ok(())
}

fn asset_path(note_id: &str, image: &str) -> Result<String, String> {
    if !document::valid_image_path(image) {
        return Err("Ruta de imagen inválida.".into());
    }
    Ok(format!(
        "assets/{}/{}",
        canonical_id(note_id)?,
        &image["images/".len()..]
    ))
}

fn canonical_id(id: &str) -> Result<String, String> {
    Uuid::parse_str(id)
        .map(|uuid| uuid.to_string())
        .map_err(|_| "El archivo contiene un identificador inválido.".to_owned())
}

fn note_path(folders: &[Folder], note_id: &str, folder_id: Option<&str>) -> Result<String, String> {
    let mut folder_path = Vec::new();
    let mut current = folder_id.map(canonical_id).transpose()?;
    while let Some(id) = current {
        let folder = folders
            .iter()
            .find(|folder| folder.id == id)
            .ok_or_else(|| "La nota pertenece a una carpeta inexistente.".to_owned())?;
        folder_path.push(folder_segment(folder));
        current = folder.parent_id.as_deref().map(canonical_id).transpose()?;
    }
    folder_path.reverse();
    let note_id = canonical_id(note_id)?;
    let directories = if folder_path.is_empty() {
        String::new()
    } else {
        format!("{}/", folder_path.join("/"))
    };
    Ok(format!("notes/{directories}{note_id}.md"))
}

fn folder_segment(folder: &Folder) -> String {
    let slug: String = folder
        .name
        .chars()
        .take(32)
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else if character == '-' || character == '_' {
                character
            } else {
                '-'
            }
        })
        .collect();
    let slug = slug.trim_matches('-');
    if slug.is_empty() {
        folder.id.clone()
    } else {
        format!("{}-{slug}", folder.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notebook_preserves_images_and_folders() {
        let path = std::env::temp_dir().join(format!("{}.mdfz", Uuid::new_v4()));
        let mut workspace = Workspace::new("Prueba");
        let folder = workspace.add_folder("Carpeta", None);
        let id = workspace.add_note("Nota", Some(folder.clone()));
        let image = Attachment {
            path: format!("images/{}.png", Uuid::new_v4()),
            data: vec![1, 2, 3],
        };
        let note = workspace.note_mut(&id).unwrap();
        note.body = format!("![imagen]({})", image.path);
        note.attachments.push(image);
        save(&path, &workspace).unwrap();
        let loaded = load(&path).unwrap();
        let _ = std::fs::remove_file(path);
        let note = loaded.note(&id).unwrap();
        assert_eq!(note.folder_id.as_deref(), Some(folder.as_str()));
        assert_eq!(note.attachments[0].data, vec![1, 2, 3]);
    }
}
