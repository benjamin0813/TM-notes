use crate::model::{Attachment, Note};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::File,
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
};
use uuid::Uuid;
use zip::{write::FileOptions, CompressionMethod, ZipArchive, ZipWriter};

pub const MAX_IMAGE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_BODY_BYTES: u64 = 16 * 1024 * 1024;
const MAX_IMAGES: usize = 100;
const MAX_DOCUMENT_BYTES: u64 = 128 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
struct Manifest {
    format: String,
    version: u32,
    title: String,
    images: Vec<String>,
}

pub fn valid_image_path(path: &str) -> bool {
    let Some(name) = path.strip_prefix("images/") else {
        return false;
    };
    let Some((id, ext)) = name.rsplit_once('.') else {
        return false;
    };
    matches!(ext, "png" | "jpg") && Uuid::parse_str(id).is_ok_and(|u| u.to_string() == id)
}

pub fn validate_images(images: &[Attachment]) -> Result<u64, String> {
    if images.len() > MAX_IMAGES {
        return Err("Demasiadas imágenes en el documento.".into());
    }
    let mut paths = HashSet::new();
    let mut total = 0;
    for image in images {
        if !valid_image_path(&image.path) || !paths.insert(&image.path) {
            return Err("Una imagen tiene una ruta inválida o duplicada.".into());
        }
        if image.data.len() as u64 > MAX_IMAGE_BYTES {
            return Err("Una imagen excede el tamaño permitido.".into());
        }
        total += image.data.len() as u64;
    }
    if total > MAX_DOCUMENT_BYTES {
        return Err("Las imágenes exceden el tamaño permitido.".into());
    }
    Ok(total)
}

fn image_extension(bytes: &[u8]) -> Result<&'static str, String> {
    match image::guess_format(bytes) {
        Ok(image::ImageFormat::Png) => Ok("png"),
        Ok(image::ImageFormat::Jpeg) => Ok("jpg"),
        _ => Err("Selecciona una imagen PNG o JPEG.".into()),
    }
}

fn read_image(path: &Path) -> Result<Attachment, String> {
    let file = File::open(path).map_err(|e| format!("No se pudo abrir la imagen: {e}"))?;
    let mut data = Vec::new();
    file.take(MAX_IMAGE_BYTES + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > MAX_IMAGE_BYTES {
        return Err("La imagen excede 16 MB.".into());
    }
    let extension = image_extension(&data)?;
    Ok(Attachment {
        path: format!("images/{}.{extension}", Uuid::new_v4()),
        data,
    })
}

pub fn attach_image(note: &mut Note, path: &Path) -> Result<(), String> {
    let image = read_image(path)?;
    if note.attachments.len() >= MAX_IMAGES {
        return Err("Demasiadas imágenes.".into());
    }
    let alt = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imagen")
        .replace(['[', ']'], "");
    if !note.body.is_empty() && !note.body.ends_with('\n') {
        note.body.push('\n');
    }
    note.body.push_str(&format!("![{alt}]({})\n", image.path));
    note.attachments.push(image);
    Ok(())
}

pub fn preview(image: &Attachment) -> Option<eframe::egui::ColorImage> {
    let dimensions = image::ImageReader::new(Cursor::new(&image.data))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()?;
    if dimensions.0 > 4096 || dimensions.1 > 4096 {
        return None;
    }
    let rgba = image::load_from_memory(&image.data).ok()?.into_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Some(eframe::egui::ColorImage::from_rgba_unmultiplied(
        size,
        rgba.as_raw(),
    ))
}

pub fn write_atomic(
    path: &Path,
    write: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let id = Uuid::new_v4();
    let temp = parent.join(format!(".tm-{id}.tmp"));
    let backup = parent.join(format!(".tm-{id}.bak"));
    if let Err(error) = write(&temp) {
        let _ = std::fs::remove_file(&temp);
        return Err(error);
    }
    let existed = path.exists();
    if existed {
        if let Err(error) = std::fs::rename(path, &backup) {
            let _ = std::fs::remove_file(&temp);
            return Err(format!("No se pudo preparar el guardado: {error}"));
        }
    }
    if let Err(error) = std::fs::rename(&temp, path) {
        if existed {
            let _ = std::fs::rename(&backup, path);
        }
        let _ = std::fs::remove_file(&temp);
        return Err(format!("No se pudo guardar: {error}"));
    }
    if existed {
        let _ = std::fs::remove_file(backup);
    }
    Ok(())
}

pub fn save(path: &Path, note: &Note) -> Result<(), String> {
    validate_images(&note.attachments)?;
    if note.body.len() as u64 > MAX_BODY_BYTES {
        return Err("El documento es demasiado grande.".into());
    }
    write_atomic(path, |temp| {
        let file = File::create(temp).map_err(|e| e.to_string())?;
        let mut zip = ZipWriter::new(file);
        let opts = FileOptions::default().compression_method(CompressionMethod::Deflated);
        let manifest = Manifest {
            format: "T&M MDIZ".into(),
            version: 1,
            title: note.title.clone(),
            images: note.attachments.iter().map(|a| a.path.clone()).collect(),
        };
        zip.start_file("manifest.json", opts)
            .map_err(|e| e.to_string())?;
        zip.write_all(&serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        zip.start_file("document.md", opts)
            .map_err(|e| e.to_string())?;
        zip.write_all(note.body.as_bytes())
            .map_err(|e| e.to_string())?;
        for image in &note.attachments {
            zip.start_file(&image.path, opts)
                .map_err(|e| e.to_string())?;
            zip.write_all(&image.data).map_err(|e| e.to_string())?;
        }
        zip.finish().map_err(|e| e.to_string())?;
        Ok(())
    })
}

fn read_entry(zip: &mut ZipArchive<File>, name: &str, limit: u64) -> Result<Vec<u8>, String> {
    let entry = zip
        .by_name(name)
        .map_err(|e| format!("Falta «{name}»: {e}"))?;
    if entry.size() > limit {
        return Err(format!("«{name}» excede el tamaño permitido."));
    }
    let mut data = Vec::new();
    entry
        .take(limit + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > limit {
        return Err("Elemento demasiado grande.".into());
    }
    Ok(data)
}

pub fn load(path: &Path) -> Result<Note, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut zip = ZipArchive::new(file).map_err(|e| format!("MDIZ inválido: {e}"))?;
    if zip.len() > MAX_IMAGES + 2 {
        return Err("El documento contiene demasiados elementos.".into());
    }
    let manifest: Manifest =
        serde_json::from_slice(&read_entry(&mut zip, "manifest.json", 1024 * 1024)?)
            .map_err(|e| format!("Índice MDIZ inválido: {e}"))?;
    if manifest.format != "T&M MDIZ" || manifest.version != 1 || manifest.images.len() > MAX_IMAGES
    {
        return Err("Formato MDIZ incompatible.".into());
    }
    let body = String::from_utf8(read_entry(&mut zip, "document.md", MAX_BODY_BYTES)?)
        .map_err(|e| e.to_string())?;
    let mut attachments = Vec::new();
    let mut total = body.len() as u64;
    for path in manifest.images {
        if !valid_image_path(&path) {
            return Err("Ruta de imagen inválida.".into());
        }
        let data = read_entry(&mut zip, &path, MAX_IMAGE_BYTES)?;
        total += data.len() as u64;
        if total > MAX_DOCUMENT_BYTES {
            return Err("Documento demasiado grande.".into());
        }
        attachments.push(Attachment { path, data });
    }
    validate_images(&attachments)?;
    Ok(Note {
        id: Uuid::new_v4().to_string(),
        title: manifest.title,
        folder_id: None,
        body,
        attachments,
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlainFormat {
    pub bom: bool,
    pub crlf: bool,
}

impl PlainFormat {
    pub fn detect(bytes: &[u8]) -> Self {
        let bom = bytes.starts_with(&[0xef, 0xbb, 0xbf]);
        let crlf = bytes.windows(2).filter(|pair| *pair == b"\r\n").count();
        let lf = bytes.iter().filter(|&&byte| byte == b'\n').count();
        Self {
            bom,
            crlf: crlf > 0 && crlf * 2 >= lf,
        }
    }

    pub fn encode(self, text: &str) -> String {
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        let lines = if self.crlf {
            normalized.replace('\n', "\r\n")
        } else {
            normalized
        };
        if self.bom {
            format!("\u{feff}{lines}")
        } else {
            lines
        }
    }
}

pub fn read_plain(path: &Path) -> Result<(String, PlainFormat), String> {
    let file = File::open(path).map_err(|e| format!("No se pudo abrir el texto: {e}"))?;
    let mut bytes = Vec::new();
    file.take(MAX_BODY_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BODY_BYTES {
        return Err("El documento excede el tamaño permitido.".into());
    }
    let format = PlainFormat::detect(&bytes);
    let text = String::from_utf8(bytes).map_err(|e| format!("El texto no es UTF-8: {e}"))?;
    let text = text
        .strip_prefix('\u{feff}')
        .unwrap_or(&text)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    Ok((text, format))
}

pub fn import_markdown(path: &Path) -> Result<Note, String> {
    let (original, _) = read_plain(path)?;
    let mut note = Note {
        id: Uuid::new_v4().to_string(),
        title: path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Documento")
            .into(),
        folder_id: None,
        body: String::new(),
        attachments: Vec::new(),
    };
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let base = parent.canonicalize().ok();
    let mut rest = original.as_str();
    while let Some(start) = rest.find("![") {
        note.body.push_str(&rest[..start]);
        let tail = &rest[start..];
        let Some(mid) = tail.find("](") else {
            note.body.push_str(tail);
            rest = "";
            break;
        };
        let Some(end) = tail[mid + 2..].find(')').map(|i| i + mid + 2) else {
            note.body.push_str(tail);
            rest = "";
            break;
        };
        let reference = &tail[mid + 2..end];
        let candidate: PathBuf = parent.join(reference);
        let local = !reference.contains("://")
            && !Path::new(reference).is_absolute()
            && candidate
                .canonicalize()
                .ok()
                .zip(base.as_ref())
                .is_some_and(|(p, b)| p.starts_with(b));
        let image = if local && note.attachments.len() < MAX_IMAGES {
            read_image(&candidate).ok()
        } else {
            None
        };
        if let Some(image) = image {
            note.body.push_str(&tail[..mid + 2]);
            note.body.push_str(&image.path);
            note.body.push(')');
            note.attachments.push(image);
        } else {
            note.body.push_str(&tail[..=end]);
        }
        rest = &tail[end + 1..];
    }
    note.body.push_str(rest);
    validate_images(&note.attachments)?;
    Ok(note)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plain_format_preserves_bom_and_crlf() {
        let format = PlainFormat::detect(b"\xef\xbb\xbfuno\r\ndos\r\n");
        assert_eq!(
            format,
            PlainFormat {
                bom: true,
                crlf: true
            }
        );
        assert_eq!(format.encode("uno\ndos\n"), "\u{feff}uno\r\ndos\r\n");
        assert_eq!(PlainFormat::default().encode("uno\r\ndos"), "uno\ndos");
    }

    #[test]
    fn mdiz_round_trip() {
        let path = std::env::temp_dir().join(format!("{}.mdiz", Uuid::new_v4()));
        let image = Attachment {
            path: format!("images/{}.png", Uuid::new_v4()),
            data: vec![1, 2, 3],
        };
        let note = Note {
            id: Uuid::new_v4().to_string(),
            title: "Prueba".into(),
            folder_id: None,
            body: format!("![imagen]({})", image.path),
            attachments: vec![image],
        };
        save(&path, &note).unwrap();
        let loaded = load(&path).unwrap();
        let _ = std::fs::remove_file(path);
        assert_eq!(loaded.body, note.body);
        assert_eq!(loaded.attachments[0].data, note.attachments[0].data);
        assert_eq!(loaded.attachments[0].path, note.attachments[0].path);
    }
}
