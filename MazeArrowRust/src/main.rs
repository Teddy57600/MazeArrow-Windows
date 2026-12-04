//! MazeArrow, version Rust (egui) : casse-tête de flèches à faire sortir dans le bon ordre.
#![windows_subsystem = "windows"]

mod app;
mod board;
mod game;
mod settings;
mod sounds;
mod theme;
mod win;

use eframe::egui;
use settings::Settings;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // Vérification interne : MazeArrowRust.exe --selftest <fichier de rapport>
    if args.len() == 2 && args[0] == "--selftest" {
        let _ = std::fs::write(&args[1], game::selftest());
        return Ok(());
    }

    // Parcours automatique de l'interface : MazeArrowRust.exe --autotest <dossier de captures>
    let mut autotest = None;
    let settings = if args.len() == 2 && args[0] == "--autotest" {
        let dir = std::path::PathBuf::from(&args[1]);
        let _ = std::fs::create_dir_all(&dir);
        autotest = Some(app::AutoTest::new(dir));
        Settings { sound: false, read_only: true, ..Default::default() }
    } else {
        // Instance unique : un second lancement réactive la fenêtre déjà ouverte.
        if !win::single_instance(app::TITLE) {
            return Ok(());
        }
        Settings::load()
    };

    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon-256.png")).unwrap_or_default();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(app::TITLE)
            .with_inner_size([1164.0, 801.0])
            .with_min_inner_size([804.0, 561.0])
            .with_icon(icon),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        app::TITLE,
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, settings, autotest)))),
    )
}
