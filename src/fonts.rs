use egui::{FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

pub fn load_android_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let paths = [
        "/system/fonts/Roboto-Regular.ttf",
        "/system/fonts/NotoSansSymbols-Regular-Subsetted.ttf",
        "/system/fonts/NotoSansSymbols2-Regular.ttf",
    ];
    for (i, path) in paths.iter().enumerate() {
        if let Ok(bytes) = std::fs::read(path) {
            let name = format!("android_font_{i}");
            fonts.font_data.insert(name.clone(), Arc::new(FontData::from_owned(bytes)));
            fonts.families.entry(FontFamily::Proportional).or_default().push(name);
        }
    }
    ctx.set_fonts(fonts);
}

