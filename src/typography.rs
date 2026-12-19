use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let files: &[(&str, &[u8])] = &[
        ("garamond", include_bytes!("../assets/fonts/EBGaramond.ttf")),
        ("garamond-bold", include_bytes!("../assets/fonts/EBGaramond-Bold.ttf")),
        ("garamond-italic", include_bytes!("../assets/fonts/EBGaramond-Italic.ttf")),
        ("hanken", include_bytes!("../assets/fonts/Hanken-Medium.ttf")),
        ("fell", include_bytes!("../assets/fonts/IMFellEnglish.ttf")),
    ];
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    for (name, bytes) in files {
        fonts.font_data.insert((*name).to_owned(), FontData::from_static(bytes).into());
        let mut family = vec![(*name).to_owned()];
        family.extend(fallback.iter().cloned());
        fonts.families.insert(FontFamily::Name((*name).into()), family);
    }
    ctx.set_fonts(fonts);
}
