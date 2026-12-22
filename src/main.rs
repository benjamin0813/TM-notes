#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod app;
mod archive;
mod brand;
mod document;
mod library;
mod markdown;
mod model;
mod open_events;
mod typography;

use app::NotesApp;

fn main() -> eframe::Result<()> {
    #[cfg(feature = "ui-review")]
    let narrow = std::env::var("TM_NOTES_REVIEW_SCENE").as_deref() == Ok("narrow");
    #[cfg(not(feature = "ui-review"))]
    let narrow = false;
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("T&M Notes")
            .with_app_id("tm-notes")
            .with_icon(brand::icon())
            .with_inner_size(if narrow {
                [740.0, 600.0]
            } else {
                [1120.0, 760.0]
            })
            .with_min_inner_size([600.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "T&M Notes",
        options,
        Box::new(|cc| Ok(Box::new(NotesApp::new(cc)))),
    )
}
