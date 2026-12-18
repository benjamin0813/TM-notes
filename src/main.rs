mod app;
mod archive;
mod model;

use app::NotesApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("T&M Notes")
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([760.0, 540.0]),
        ..Default::default()
    };

    eframe::run_native(
        "T&M Notes",
        options,
        Box::new(|cc| Ok(Box::new(NotesApp::new(cc)))),
    )
}
