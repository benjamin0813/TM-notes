use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const FORMAT_VERSION: u32 = 1;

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
        });
        id
    }

    pub fn note(&self, id: &str) -> Option<&Note> {
        self.notes.iter().find(|note| note.id == id)
    }

    pub fn note_mut(&mut self, id: &str) -> Option<&mut Note> {
        self.notes.iter_mut().find(|note| note.id == id)
    }

    pub fn folder_mut(&mut self, id: &str) -> Option<&mut Folder> {
        self.folders.iter_mut().find(|folder| folder.id == id)
    }

    pub fn folder_exists(&self, id: &str) -> bool {
        self.folders.iter().any(|folder| folder.id == id)
    }
}
