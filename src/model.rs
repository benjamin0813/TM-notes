use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const FORMAT_VERSION: u32 = 2;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Workspace {
    pub format_version: u32,
    pub creator: String,
    pub folders: Vec<Folder>,
    pub notes: Vec<Note>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub folder_id: Option<String>,
    pub body: String,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Attachment {
    pub path: String,
    pub data: Vec<u8>,
}

impl Workspace {
    pub fn new(creator: impl Into<String>) -> Self {
        Self {
            format_version: FORMAT_VERSION,
            creator: creator.into(),
            folders: Vec::new(),
            notes: Vec::new(),
        }
    }

    pub fn add_folder(&mut self, name: impl Into<String>, parent_id: Option<String>) -> String {
        let id = Uuid::new_v4().to_string();
        self.folders.push(Folder {
            id: id.clone(),
            name: name.into(),
            parent_id,
        });
        id
    }

    pub fn add_note(&mut self, title: impl Into<String>, folder_id: Option<String>) -> String {
        let id = Uuid::new_v4().to_string();
        self.notes.push(Note {
            id: id.clone(),
            title: title.into(),
            folder_id,
            body: String::new(),
            attachments: Vec::new(),
        });
        id
    }

    pub fn note(&self, id: &str) -> Option<&Note> {
        self.notes.iter().find(|note| note.id == id)
    }

    pub fn note_mut(&mut self, id: &str) -> Option<&mut Note> {
        self.notes.iter_mut().find(|note| note.id == id)
    }

    pub fn move_note_to(
        &mut self,
        id: &str,
        destination: &mut Workspace,
        folder: Option<String>,
    ) -> Result<(), String> {
        if folder
            .as_ref()
            .is_some_and(|f| !destination.folders.iter().any(|item| &item.id == f))
        {
            return Err("La carpeta de destino no existe.".to_owned());
        }
        if destination.note(id).is_some() {
            return Err("El cuaderno de destino ya contiene esta nota.".to_owned());
        }
        let index = self
            .notes
            .iter()
            .position(|n| n.id == id)
            .ok_or("La nota ya no existe.")?;
        let mut note = self.notes.remove(index);
        note.folder_id = folder;
        destination.notes.push(note);
        Ok(())
    }

    pub fn place_note(&mut self, id: &str, folder: Option<String>) -> Result<(), String> {
        if folder
            .as_ref()
            .is_some_and(|f| !self.folders.iter().any(|item| &item.id == f))
        {
            return Err("La carpeta de destino no existe.".to_owned());
        }
        self.note_mut(id).ok_or("La nota ya no existe.")?.folder_id = folder;
        Ok(())
    }

    pub fn folder_mut(&mut self, id: &str) -> Option<&mut Folder> {
        self.folders.iter_mut().find(|folder| folder.id == id)
    }
}
