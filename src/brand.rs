use eframe::egui;
use std::sync::Arc;

pub fn icon() -> Arc<egui::IconData> {
    let rgba = include_bytes!("../assets/TM-Notes.rgba").to_vec();
    Arc::new(egui::IconData {
        rgba,
        width: 256,
        height: 256,
    })
}
