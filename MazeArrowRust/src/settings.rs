//! Réglages et progression. Le fichier est le même que celui de la version .NET
//! (%AppData%\MazeArrow\settings.json) : la progression est commune aux deux versions.
//! Tout champ ajouté ici doit l'être aussi côté .NET, sinon il serait perdu au premier
//! enregistrement par l'autre version.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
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
    pub undo_used: bool,
}

/// Meilleur résultat obtenu sur un niveau.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct LevelRecord {
    pub stars: i32,
    pub time: f64,
}

/// Position et taille de la fenêtre hors agrandissement : X, Y = coin de la fenêtre,
/// W, H = taille de la zone de jeu (sans le cadre), pour que les deux versions s'accordent.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct WindowPlacement {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub maximized: bool,
    pub fullscreen: bool,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase", default)]
pub struct Settings {
    pub dark: bool,
    pub zen: bool,
    pub sound: bool,
    pub colored: bool,
    pub difficulty: usize,
    /// Niveau en cours, par difficulté.
    pub levels: Vec<i32>,
    /// Plus haut niveau atteint, par difficulté : tous les niveaux jusqu'à celui-ci sont jouables.
    pub unlocked: Vec<i32>,
    pub total_stars: i32,
    pub current: Option<SavedGame>,
    pub tutorial_done: bool,
    /// Meilleurs résultats, par clé « difficulté-niveau ».
    pub records: BTreeMap<String, LevelRecord>,
    pub window: Option<WindowPlacement>,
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
            unlocked: vec![1; 5],
            total_stars: 0,
            current: None,
            tutorial_done: false,
            records: BTreeMap::new(),
            window: None,
            read_only: false,
        }
    }
}

fn file_path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("MazeArrow").join("settings.json"))
}

pub fn record_key(difficulty: usize, level: i32) -> String {
    format!("{difficulty}-{level}")
}

impl Settings {
    pub fn record(&self, difficulty: usize, level: i32) -> Option<&LevelRecord> {
        self.records.get(&record_key(difficulty, level))
    }

    pub fn load() -> Self {
        let loaded = file_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|text| serde_json::from_str::<Settings>(text.trim_start_matches('\u{feff}')).ok());
        match loaded {
            Some(mut s) => {
                if s.levels.len() != 5 {
                    s.levels = vec![1; 5];
                }
                if s.unlocked.len() != 5 {
                    s.unlocked = vec![1; 5];
                }
                for i in 0..5 {
                    s.levels[i] = s.levels[i].max(1);
                    s.unlocked[i] = s.unlocked[i].max(s.levels[i]);
                }
                s.difficulty = s.difficulty.min(4);
                // Un joueur qui a déjà progressé (fichier d'une version antérieure) n'a pas besoin du tutoriel.
                if !s.tutorial_done && (s.total_stars > 0 || s.unlocked.iter().any(|&l| l > 1)) {
                    s.tutorial_done = true;
                }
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
