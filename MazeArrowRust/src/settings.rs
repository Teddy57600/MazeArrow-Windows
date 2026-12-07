//! Réglages et progression, dans %AppData%\MazeArrow\settings.json (champs en PascalCase).
//! L'ancienne version .NET (jusqu'à la 1.2.0) lit et écrit le même fichier, mais ignore, et
//! donc efface, tout champ ajouté depuis.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct SavedGame {
    pub gen_version: i32,
    pub difficulty: usize,
    /// Rythme de la difficulté progressive avec lequel le niveau a été créé.
    pub speed: usize,
    pub level: i32,
    pub removed: Vec<usize>,
    pub errors: i32,
    pub lives: i32,
    pub elapsed: f64,
    pub undo_used: bool,
}

/// Défi du jour : dernier jour réussi (numéro de jour, 0 = jamais), série en cours à ce jour-là,
/// meilleure série, nombre de défis réussis, et résultat du dernier défi réussi.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct Daily {
    pub last_day: i32,
    pub streak: i32,
    pub best_streak: i32,
    pub done: i32,
    pub stars: i32,
    pub time: f64,
}

/// Compteurs de jeu, tenus depuis la version 1.10.0 (tutoriel exclu).
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct Stats {
    pub arrows_out: i64,
    pub mistakes: i64,
    pub wins: i64,
    pub perfect: i64,
    pub best_combo: i32,
    pub hints: i64,
    pub play_seconds: f64,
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
    /// Fond sombre : tenu à jour d'après `theme`, pour les versions antérieures à la 1.13.0.
    pub dark: bool,
    /// Thème (indice de `theme::THEME_NAMES`) ; -1 = pas encore choisi, on suit alors `dark`.
    pub theme: i32,
    pub zen: bool,
    pub sound: bool,
    pub colored: bool,
    pub difficulty: usize,
    /// Rythme de la difficulté progressive (indice de `game::SPEED_NAMES`). Le niveau atteint est
    /// commun aux trois rythmes ; les records sont tenus par rythme.
    pub progress_speed: usize,
    /// Niveau en cours, par difficulté.
    pub levels: Vec<i32>,
    /// Plus haut niveau atteint, par difficulté : tous les niveaux jusqu'à celui-ci sont jouables.
    pub unlocked: Vec<i32>,
    pub total_stars: i32,
    pub current: Option<SavedGame>,
    pub tutorial_done: bool,
    /// Meilleurs résultats, par clé « difficulté-niveau » ; en difficulté progressive aux rythmes
    /// normal et rapide, « 0n-niveau » et « 0r-niveau » (le rythme lent garde les clés d'origine).
    pub records: BTreeMap<String, LevelRecord>,
    /// Version des niveaux auxquels correspondent les records des rythmes normal et rapide
    /// (`RHYTHM_RECORDS`). Absent d'un fichier plus ancien, donc lu à 0.
    #[serde(default)]
    pub rhythm_records: i32,
    pub window: Option<WindowPlacement>,
    /// Réduction de l'affichage choisie à la molette, gardée d'un niveau à l'autre (1 = taille normale).
    pub zoom: f64,
    /// Limite basse du zoom arrière, réglable dans les options (1 = pas de réduction).
    pub min_zoom: f64,
    /// Animations réduites : pas de tracé d'ouverture, de sillage, de pulsation ni d'onde finale.
    pub reduced_motion: bool,
    /// Aide visuelle : les flèches qui peuvent sortir respirent doucement.
    pub highlight_free: bool,
    /// Aide visuelle : halo bref sur les flèches qu'une sortie vient de libérer.
    pub freed_halo: bool,
    /// Langue de l'interface : "fr", "en", ou vide pour suivre celle de Windows.
    pub language: String,
    /// Jeu de sons (indice de `sounds::SET_NAMES`) : 0 = marimba, par défaut.
    pub sound_set: usize,
    pub daily: Daily,
    pub stats: Stats,
    /// Vrai pendant l'autotest : rien n'est lu ni écrit sur le disque.
    #[serde(skip)]
    pub read_only: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            dark: false,
            theme: -1,
            zen: false,
            sound: true,
            colored: true,
            difficulty: 0,
            progress_speed: crate::game::SPEED_NORMAL,
            levels: vec![1; 5],
            unlocked: vec![1; 5],
            total_stars: 0,
            current: None,
            tutorial_done: false,
            records: BTreeMap::new(),
            rhythm_records: RHYTHM_RECORDS,
            window: None,
            zoom: 1.0,
            min_zoom: 0.4,
            reduced_motion: false,
            highlight_free: false,
            freed_halo: true,
            language: String::new(),
            sound_set: 0,
            daily: Daily::default(),
            stats: Stats::default(),
            read_only: false,
        }
    }
}

fn file_path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("MazeArrow").join("settings.json"))
}

/// À incrémenter quand les niveaux des rythmes normal et rapide changent : leurs records, qui
/// décrivent alors d'autres niveaux, sont effacés au chargement. Le total d'étoiles est gardé.
const RHYTHM_RECORDS: i32 = 1;

impl Settings {
    /// Thème en cours : celui qui a été choisi, sinon clair ou sombre selon `dark`.
    pub fn theme_id(&self) -> usize {
        if (0..crate::theme::THEME_NAMES.len() as i32).contains(&self.theme) { self.theme as usize } else { self.dark as usize }
    }

    /// Rythme qui s'applique à une difficulté : celui des options en progressif, aucun ailleurs.
    pub fn speed_for(&self, difficulty: usize) -> usize {
        if difficulty == 0 { self.progress_speed } else { 0 }
    }

    /// Début des clés de records d'une difficulté, au rythme en cours.
    pub fn record_prefix(&self, difficulty: usize) -> String {
        match self.speed_for(difficulty) {
            0 => format!("{difficulty}-"),
            1 => format!("{difficulty}n-"),
            _ => format!("{difficulty}r-"),
        }
    }

    pub fn record_key(&self, difficulty: usize, level: i32) -> String {
        format!("{}{level}", self.record_prefix(difficulty))
    }

    pub fn record(&self, difficulty: usize, level: i32) -> Option<&LevelRecord> {
        self.records.get(&self.record_key(difficulty, level))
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
                s.progress_speed = s.progress_speed.min(2);
                s.sound_set = s.sound_set.min(crate::sounds::SET_NAMES.len() - 1);
                if s.rhythm_records != RHYTHM_RECORDS {
                    s.records.retain(|k, _| !k.starts_with("0n-") && !k.starts_with("0r-"));
                    s.rhythm_records = RHYTHM_RECORDS;
                }
                s.min_zoom = if s.min_zoom.is_finite() { s.min_zoom.clamp(0.25, 1.0) } else { 0.4 };
                s.zoom = if s.zoom.is_finite() { s.zoom.clamp(s.min_zoom, 1.0) } else { 1.0 };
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
