use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontTweak};

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let files: &[(&str, &[u8])] = &[
        ("garamond", include_bytes!("../assets/fonts/EBGaramond.ttf")),
        (
            "garamond-bold",
            include_bytes!("../assets/fonts/EBGaramond-Bold.ttf"),
        ),
        (
            "garamond-italic",
            include_bytes!("../assets/fonts/EBGaramond-Italic.ttf"),
        ),
        (
            "hanken",
            include_bytes!("../assets/fonts/Hanken-Medium.ttf"),
        ),
        ("fell", include_bytes!("../assets/fonts/IMFellEnglish.ttf")),
        (
            "space",
            include_bytes!("../assets/fonts/SpaceGrotesk-400.ttf"),
        ),
        (
            "space-medium",
            include_bytes!("../assets/fonts/SpaceGrotesk-500.ttf"),
        ),
        (
            "space-semibold",
            include_bytes!("../assets/fonts/SpaceGrotesk-600.ttf"),
        ),
        (
            "garamond-medium",
            include_bytes!("../assets/fonts/Garamond-500.ttf"),
        ),
        (
            "code-label-medium",
            include_bytes!("../assets/fonts/Garamond-500.ttf"),
        ),
        (
            "code-label",
            include_bytes!("../assets/fonts/EBGaramond.ttf"),
        ),
        (
            "code-label-bold",
            include_bytes!("../assets/fonts/EBGaramond-Bold.ttf"),
        ),
        (
            "code-label-italic",
            include_bytes!("../assets/fonts/EBGaramond-Italic.ttf"),
        ),
        (
            "code-label-fell",
            include_bytes!("../assets/fonts/IMFellEnglish.ttf"),
        ),
    ];
    let fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    for (name, bytes) in files {
        fonts
            .font_data
            .insert((*name).to_owned(), FontData::from_static(bytes).into());
        let mut family = vec![(*name).to_owned()];
        family.extend(fallback.iter().cloned());
        fonts
            .families
            .insert(FontFamily::Name((*name).into()), family);
    }
    // Code blocks retain their own monospace font instance.
    let mono_family = fonts
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();
    if let Some(data) = mono_family
        .first()
        .and_then(|name| fonts.font_data.get(name))
        .cloned()
    {
        {
            let (name, offset) = ("code-block", 1.0);
            let adjusted = (*data).clone().tweak(FontTweak {
                y_offset: offset,
                ..Default::default()
            });
            fonts.font_data.insert(name.to_owned(), adjusted.into());
            let mut family = vec![name.to_owned()];
            family.extend(mono_family.iter().cloned());
            fonts.families.insert(FontFamily::Name(name.into()), family);
        }
    }
    ctx.set_fonts(fonts);
}
