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
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(app::TITLE)
        .with_min_inner_size([954.0, 561.0])
        .with_icon(icon);

    // Fenêtre telle qu'elle était à la dernière fermeture (taille, position, agrandie, plein écran).
    let mut centered = true;
    match &settings.window {
        Some(w) if w.w >= 300.0 && w.h >= 200.0 => {
            viewport = viewport.with_inner_size([w.w as f32, w.h as f32]);
            let (left, top, width, height) = win::virtual_screen();
            let visible = w.x + w.w - 100.0 >= left
                && w.x + 100.0 <= left + width
                && w.y >= top - 10.0
                && w.y + 60.0 <= top + height;
            if visible {
                viewport = viewport.with_position([w.x as f32, w.y as f32]);
                centered = false;
            }
            if w.maximized {
                viewport = viewport.with_maximized(true);
            }
            // Le plein écran, lui, est rétabli par l'application une fois la fenêtre affichée.
        }
        _ => viewport = viewport.with_inner_size([1164.0, 801.0]),
    }

    let options = eframe::NativeOptions { viewport, centered, ..Default::default() };
    eframe::run_native(
        app::TITLE,
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, settings, autotest)))),
    )
}
