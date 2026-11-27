#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod backend;
mod config;
mod i18n;
mod icons;
mod ui;

use egui::{FontData, FontDefinitions, FontFamily, IconData, ViewportBuilder};
use std::sync::Arc;
use ui::VeilLauncherApp;

static FONT_INTER_MED: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
static FONT_INTER_BOLD: &[u8] = include_bytes!("../assets/fonts/Inter-Bold.ttf");
static FONT_INTER_EXTRABOLD: &[u8] = include_bytes!("../assets/fonts/Inter-ExtraBold.ttf");
static FONT_RUBIK_SCRIBBLE: &[u8] = include_bytes!("../assets/fonts/RubikScribble-Regular.ttf");
static FONT_RUBIK_DISTRESSED: &[u8] = include_bytes!("../assets/fonts/RubikDistressed-Regular.ttf");
static ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "InterMedium".to_owned(),
        Arc::new(FontData::from_static(FONT_INTER_MED)),
    );
    fonts.font_data.insert(
        "InterBold".to_owned(),
        Arc::new(FontData::from_static(FONT_INTER_BOLD)),
    );
    fonts.font_data.insert(
        "InterExtraBold".to_owned(),
        Arc::new(FontData::from_static(FONT_INTER_EXTRABOLD)),
    );
    fonts.font_data.insert(
        "RubikScribble".to_owned(),
        Arc::new(FontData::from_static(FONT_RUBIK_SCRIBBLE)),
    );
    fonts.font_data.insert(
        "RubikDistressed".to_owned(),
        Arc::new(FontData::from_static(FONT_RUBIK_DISTRESSED)),
    );

    if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
        prop.insert(0, "InterMedium".to_owned());
    }

    fonts.families.insert(
        FontFamily::Name("InterBold".into()),
        vec!["InterBold".to_owned(), "InterMedium".to_owned()],
    );
    fonts.families.insert(
        FontFamily::Name("InterExtraBold".into()),
        vec!["InterExtraBold".to_owned(), "InterBold".to_owned()],
    );
    fonts.families.insert(
        FontFamily::Name("RubikScribble".into()),
        vec!["RubikScribble".to_owned(), "InterExtraBold".to_owned()],
    );
    fonts.families.insert(
        FontFamily::Name("RubikDistressed".into()),
        vec!["RubikDistressed".to_owned(), "InterBold".to_owned()],
    );

    ctx.set_fonts(fonts);
}

fn load_window_icon() -> Option<Arc<IconData>> {
    let img = image::load_from_memory(ICON_PNG).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(Arc::new(IconData {
        rgba: img.into_raw(),
        width,
        height,
    }))
}

fn main() -> eframe::Result<()> {
    let mut viewport = ViewportBuilder::default()
        .with_title("VEIL RUST")
        .with_inner_size([1140.0, 660.0])
        .with_min_inner_size([960.0, 600.0])
        .with_decorations(false)
        .with_resizable(true);

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "VEIL RUST",
        options,
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            Ok(Box::new(VeilLauncherApp::new(cc)))
        }),
    )
}
