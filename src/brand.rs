use eframe::egui;
use std::sync::Arc;

pub fn icon() -> Arc<egui::IconData> {
    let size = 256usize;
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let x = (x as f32 + 0.5) / 2.56;
            let y = (y as f32 + 0.5) / 2.56;
            let dx = ((x - 50.0).abs() - 26.0).max(0.0);
            let dy = ((y - 50.0).abs() - 26.0).max(0.0);
            let mut c = [0, 0, 0, 0];
            if dx*dx + dy*dy <= 22.0*22.0 {
                let i = (((x+y)/200.0*32.0).floor() as u32).min(31) as f32 / 31.0;
                c = [(89.0+45.0*i).round() as u8, (75.0+39.0*i).round() as u8, (193.0+62.0*i).round() as u8, 255];
                if (29.0..=72.0).contains(&x) && (20.0..=80.0).contains(&y) && !(x > 59.0 && y < 20.0+x-59.0) {
                    c = [252, 252, 255, 255];
                    if x >= 59.0 && y < 34.0 { c = [164, 151, 248, 255]; }
                    if ((43.0..=46.0).contains(&y) || (52.0..=55.0).contains(&y)) && (36.0..=65.0).contains(&x)
                        || (61.0..=64.0).contains(&y) && (36.0..=57.0).contains(&x) { c = [108, 91, 208, 255]; }
                }
            }
            rgba.extend_from_slice(&c);
        }
    }
    Arc::new(egui::IconData { rgba, width: size as u32, height: size as u32 })
}
