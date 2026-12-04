//! Réglages et progression. Le fichier est le même que celui de la version .NET
//! (%AppData%\MazeArrow\settings.json) : la progression est commune aux deux versions.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct SavedGame {
    pub gen_version: i32,
    pub difficulty: usize,
    pub level: i32,
    pub removed: Vec<usize>,
    pub errors: i32,
    pub lives: i32,
    pub elapsed: f64,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase", default)]
pub struct Settings {
    pub dark: bool,
    pub zen: bool,
    pub sound: bool,
    pub colored: bool,
    pub difficulty: usize,
    pub levels: Vec<i32>,
    pub total_stars: i32,
    pub current: Option<SavedGame>,
    /// Vrai pendant l'autotest : rien n'est lu ni écrit sur le disque.
    #[serde(skip)]
    pub read_only: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            dark: false,
            zen: false,
            sound: true,
            colored: true,
            difficulty: 0,
            levels: vec![1; 5],
            total_stars: 0,
            current: None,
            read_only: false,
        }
    }
}

fn file_path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("MazeArrow").join("settings.json"))
}

impl Settings {
    pub fn load() -> Self {
        let loaded = file_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|text| serde_json::from_str::<Settings>(text.trim_start_matches('\u{feff}')).ok());
        match loaded {
            Some(mut s) => {
                if s.levels.len() != 5 {
                    s.levels = vec![1; 5];
                }
                for l in &mut s.levels {
                    *l = (*l).max(1);
                }
                s.difficulty = s.difficulty.min(4);
                s
            }
            // Premier lancement ou fichier illisible : réglages par défaut, thème du système.
            None => Settings { dark: crate::win::system_prefers_dark(), ..Default::default() },
        }
    }

    pub fn save(&self) {
        if self.read_only {
            return;
        }
        // L'enregistrement est secondaire : une erreur ne doit jamais faire planter le jeu.
        if let Some(path) = file_path() {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(json) = serde_json::to_string_pretty(self) {
                let _ = std::fs::write(path, json);
            }
        }
    }
}
