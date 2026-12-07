//! Fenêtre principale : barre du haut, plateau, tutoriel, cartes (victoire, échec, options,
//! niveaux), sauvegarde et mémorisation de la fenêtre.

use crate::board::{Board, BoardEvent};
use crate::confetti::Confetti;
use crate::game::{self, Level};
use crate::lang::{self, t};
use crate::settings::{LevelRecord, SavedGame, Settings, WindowPlacement};
use crate::sounds;
use crate::theme::THEME_NAMES;
use crate::theme::{Theme, mix};
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontFamily, FontId, Frame, Key, Layout, Margin, Rect, Sense, Stroke,
    StrokeKind, UiBuilder, Vec2, emath::TSTransform, pos2, vec2,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const TITLE: &str = concat!("MazeArrow ", env!("CARGO_PKG_VERSION"));

const PAGE_SIZE: i32 = 50;
const PROGRESS_DURATION: f64 = 0.25;
/// Étoiles de la carte de victoire : décalage entre deux étoiles et durée d'apparition, en secondes.
const STAR_STAGGER: f32 = 0.22;
const STAR_POP: f32 = 0.42;
/// Limites proposées pour le zoom arrière (1 = pas de réduction).
/// Limites proposées pour le zoom arrière : libellé français, libellé anglais, valeur.
const MIN_ZOOMS: [(&str, &str, f32); 4] =
    [("Aucun", "None", 1.0), ("×0,6", "×0.6", 0.6), ("×0,4", "×0.4", 0.4), ("×0,25", "×0.25", 0.25)];

const ICON_HEART: &str = "\u{EB52}";
const ICON_STAR: &str = "\u{E735}";
const ICON_HINT: &str = "\u{EA80}";
const ICON_RESTART: &str = "\u{E72C}";
const ICON_OPTIONS: &str = "\u{E713}";
const ICON_CHEVRON: &str = "\u{E70D}";
const ICON_UNDO: &str = "\u{E7A7}";

fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}
fn icons(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}

/// Polices de Windows : Segoe UI pour le texte, Segoe Fluent Icons pour les pictogrammes.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let dir = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts");
    let mut load = |name: &str, files: &[&str]| -> bool {
        for file in files {
            if let Ok(bytes) = std::fs::read(dir.join(file)) {
                fonts.font_data.insert(name.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
                return true;
            }
        }
        false
    };
    let has_regular = load("segoe", &["segoeui.ttf"]);
    let has_semibold = load("segoe-semibold", &["seguisb.ttf", "segoeuib.ttf"]);
    let has_icons = load("segoe-icons", &["SegoeIcons.ttf", "segmdl2.ttf"]);
    let has_symbols = load("segoe-symbols", &["seguisym.ttf"]);

    let mut base = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if has_symbols {
        base.insert(0, "segoe-symbols".to_owned());
    }
    let with = |first: Option<&str>| {
        let mut list = base.clone();
        if let Some(f) = first {
            list.insert(0, f.to_owned());
        }
        list
    };
    let regular_list = with(has_regular.then_some("segoe"));
    let semibold_list = if has_semibold { with(Some("segoe-semibold")) } else { regular_list.clone() };
    let icon_list = with(has_icons.then_some("segoe-icons"));
    fonts.families.insert(FontFamily::Proportional, regular_list);
    fonts.families.insert(FontFamily::Name("semibold".into()), semibold_list);
    fonts.families.insert(FontFamily::Name("icons".into()), icon_list);
    ctx.set_fonts(fonts);
}

#[derive(Clone, Copy, PartialEq)]
enum Card {
    None,
    Win,
    Fail,
    Options,
    Levels,
    Stats,
}

enum Action {
    /// Met la partie en pause, ou la reprend.
    TogglePause,
    /// Entre dans le défi du jour, ou en sort pour reprendre la partie normale.
    Daily,
    OpenStats,
    CloseStats,
    Hint,
    Restart,
    NextLevel,
    Undo,
    OpenOptions,
    CloseOptions,
    /// Thème (indice de `THEME_NAMES`).
    SetTheme(usize),
    SetZen(bool),
    SetDifficulty(usize),
    SetSpeed(usize),
    /// Langue de l'interface : 0 = celle de Windows, 1 = français, 2 = anglais.
    SetLanguage(usize),
    SetReducedMotion(bool),
    /// Aide sur les flèches libres : 0 = aucune, 1 = halo bref à la libération, 2 = en continu.
    SetFreeAid(usize),
    PrevLevel,
    SkipLevel,
    SetColored(bool),
    SetSound(bool),
    /// Jeu de sons (indice de `sounds::SET_NAMES`).
    SetSoundSet(usize),
    SetMinZoom(f32),
    OpenLevels,
    CloseLevels,
    LevelsDifficulty(usize),
    LevelsPage(i32),
    PickLevel(i32),
    SkipTutorial,
    ReplayTutorial,
    ToggleFullscreen,
    ExitFullscreen,
}

struct Stopwatch {
    base: f64,
    since: Option<Instant>,
}

impl Stopwatch {
    fn elapsed(&self) -> f64 {
        self.base + self.since.map_or(0.0, |s| s.elapsed().as_secs_f64())
    }
    fn start(&mut self) {
        if self.since.is_none() {
            self.since = Some(Instant::now());
        }
    }
    fn stop(&mut self) {
        self.base = self.elapsed();
        self.since = None;
    }
    fn restart(&mut self, base: f64) {
        self.base = base;
        self.since = Some(Instant::now());
    }
    fn reset(&mut self) {
        self.base = 0.0;
        self.since = None;
    }
}

/// Parcours automatique de l'interface (`--autotest dossier`) : suit le tutoriel, joue, annule une
/// erreur, ouvre les options et l'écran des niveaux, change de thème, termine un niveau et
/// enregistre des captures, sans toucher aux réglages.
pub struct AutoTest {
    dir: PathBuf,
    step: u32,
    next_at: f64,
    log: Vec<String>,
    pending: Arc<AtomicUsize>,
}

impl AutoTest {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir, step: 0, next_at: -1.0, log: Vec::new(), pending: Arc::new(AtomicUsize::new(0)) }
    }
}

pub struct App {
    s: Settings,
    theme: Theme,
    level: Level,
    level_number: i32,
    board: Board,
    lives: i32,
    errors: i32,
    combo: i32,
    undo_used: bool,
    last_remove_at: f64,
    clock: Stopwatch,
    finished: bool,
    card: Card,
    pending_card: Option<(f64, Card)>,
    win_stars: i32,
    win_lines: [String; 2],
    /// Instant où la carte de victoire est apparue : ses étoiles s'allument une à une.
    win_shown_at: f64,
    /// Confettis de la victoire, tant qu'ils volent.
    confetti: Option<Confetti>,
    /// Étape du tutoriel : 0 = pas de tutoriel, 1 à 3 = étapes guidées, 4 = fin libre.
    tutorial: u8,
    tutorial_end_at: Option<f64>,
    /// Barre de progression : valeur de départ, valeur visée (-1 = à placer sans animation),
    /// instant du départ et valeur affichée.
    progress_from: f32,
    progress_to: f32,
    progress_at: f64,
    progress_shown: f32,
    levels_diff: usize,
    levels_page: i32,
    /// Vrai pendant le défi du jour : le niveau affiché est celui de la date `date`.
    /// Pause : chronomètre arrêté, plateau voilé. `pause_at` et `resumed_at` animent le voile.
    paused: bool,
    pause_at: f64,
    resumed_at: f64,
    daily: bool,
    /// Date du défi : année, mois, jour, et son numéro de jour. Fixe pendant le parcours automatique.
    date: (i32, u32, u32),
    today: i32,
    fullscreen: bool,
    /// Plein écran à rétablir au démarrage, une fois la fenêtre affichée.
    start_fullscreen: bool,
    was_maximized: bool,
    maximized_now: bool,
    fullscreen_changed_at: f64,
    normal: Option<WindowPlacement>,
    was_focused: bool,
    theme_sent: Option<bool>,
    autotest: Option<AutoTest>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, settings: Settings, autotest: Option<AutoTest>) -> Self {
        install_fonts(&cc.egui_ctx);
        sounds::set_enabled(settings.sound);
        sounds::set_kind(settings.sound_set);
        let window = settings.window.clone();
        let mut app = Self {
            theme: Theme::new(settings.theme_id()),
            level: game::create_level(0, 1, 0),
            level_number: 1,
            board: Board::new(),
            lives: 3,
            errors: 0,
            combo: 0,
            undo_used: false,
            last_remove_at: 0.0,
            clock: Stopwatch { base: 0.0, since: None },
            finished: false,
            card: Card::None,
            pending_card: None,
            win_stars: 0,
            win_lines: [String::new(), String::new()],
            win_shown_at: 0.0,
            confetti: None,
            tutorial: 0,
            tutorial_end_at: None,
            progress_from: 0.0,
            progress_to: -1.0,
            progress_at: 0.0,
            progress_shown: 0.0,
            levels_diff: 0,
            levels_page: 0,
            paused: false,
            pause_at: 0.0,
            resumed_at: -10.0,
            daily: false,
            date: (2026, 1, 1),
            today: game::day_number(2026, 1, 1),
            fullscreen: false,
            start_fullscreen: window.as_ref().is_some_and(|w| w.fullscreen),
            was_maximized: window.as_ref().is_some_and(|w| w.maximized),
            maximized_now: false,
            fullscreen_changed_at: -10.0,
            normal: window,
            was_focused: true,
            theme_sent: None,
            autotest,
            s: settings,
        };
        app.refresh_today();
        app.board.colored = app.s.colored;
        app.board.effects = !app.s.reduced_motion;
        app.board.breathe = app.s.highlight_free;
        app.board.freed_halo = app.s.freed_halo;
        app.board.hover_enabled = app.autotest.is_none();
        app.board.set_min_zoom(app.s.min_zoom as f32);
        app.board.set_rest_zoom(app.s.zoom as f32);
        if app.s.tutorial_done {
            app.load_level(true);
        } else {
            app.start_tutorial();
        }
        app
    }

    // ---------- Niveaux ----------

    /// Retient la taille d'affichage si elle est réduite ou normale : elle sera reprise au niveau
    /// suivant et au prochain lancement. Un agrandissement, lui, ne vaut que pour le niveau en cours.
    fn remember_zoom(&mut self) {
        let zoom = self.board.zoom();
        if zoom <= 1.0 {
            self.s.zoom = zoom as f64;
            self.board.set_rest_zoom(zoom);
        }
    }

    /// Relit la date du jour (sauf pendant le parcours automatique, qui joue toujours le même défi).
    fn refresh_today(&mut self) {
        // `read_only` et non `autotest` : ce dernier est retiré de `self` le temps de chaque étape.
        if !self.s.read_only {
            self.date = crate::win::today();
            self.today = game::day_number(self.date.0, self.date.1, self.date.2);
        }
    }

    /// Série de défis en cours : elle tient tant que le défi d'hier ou d'aujourd'hui a été réussi.
    fn streak(&self) -> i32 {
        if self.s.daily.last_day >= self.today - 1 { self.s.daily.streak } else { 0 }
    }

    fn date_text(&self) -> String {
        let (y, m, d) = self.date;
        if lang::english() { format!("{y}-{m:02}-{d:02}") } else { format!("{d:02}/{m:02}/{y}") }
    }

    /// Entre dans le défi du jour ; la partie normale en cours est mise de côté pour le retour.
    fn enter_daily(&mut self) {
        if self.daily || self.tutorial > 0 || self.card != Card::None || self.pending_card.is_some() {
            return;
        }
        self.save_progress();
        self.refresh_today();
        self.daily = true;
        self.load_level(false);
    }

    /// Quitte le défi du jour et reprend la partie normale là où elle en était.
    fn leave_daily(&mut self) {
        self.daily = false;
        self.load_level(true);
    }

    fn load_level(&mut self, restore: bool) {
        self.remember_zoom();
        if self.tutorial > 0 {
            self.s.tutorial_done = true; // quitter le tutoriel par un autre chemin le termine aussi
        }
        self.tutorial = 0;
        self.tutorial_end_at = None;
        self.board.top_inset = 0.0;
        self.paused = false;

        let diff = self.s.difficulty;
        let number = self.s.levels[diff];
        self.s.unlocked[diff] = self.s.unlocked[diff].max(number);
        let speed = self.s.speed_for(diff);
        self.level = game::create_level(diff, number, speed);
        self.level_number = number;
        self.lives = 3;
        self.errors = 0;
        self.combo = 0;
        self.finished = false;
        self.undo_used = false;
        let mut base = 0.0;

        if self.daily {
            // Défi du jour : jamais repris d'une sauvegarde, et celle de la partie normale est gardée.
            self.level = game::create_daily(self.today);
        } else if let Some(saved) = self.s.current.take() {
            if restore
                && saved.gen_version == game::GEN_VERSION
                && saved.difficulty == diff
                && saved.speed == speed
                && saved.level == number
                && (self.s.zen || saved.lives > 0)
            {
                for &id in &saved.removed {
                    if id < self.level.arrows.len() {
                        self.level.remove(id);
                    }
                }
                if self.level.remaining() > 0 {
                    self.errors = saved.errors;
                    self.lives = saved.lives.clamp(1, 3);
                    self.undo_used = saved.undo_used;
                    base = saved.elapsed;
                } else {
                    self.level = game::create_level(diff, number, speed);
                }
            }
        }

        self.board.set_level(&self.level);
        self.board.input_enabled = true;
        self.card = Card::None;
        self.pending_card = None;
        self.confetti = None;
        self.progress_to = -1.0; // nouvelle partie : la barre se place sans animation
        self.clock.restart(base);
    }

    /// Barre de progression : part des flèches déjà sorties. Elle avance en douceur à chaque flèche.
    fn update_progress(&mut self, ctx: &egui::Context, now: f64) {
        let total = self.level.arrows.len();
        let target = if total == 0 { 0.0 } else { 1.0 - self.level.remaining() as f32 / total as f32 };
        if self.progress_to < 0.0 {
            self.progress_from = target;
            self.progress_to = target;
        } else if target != self.progress_to {
            self.progress_from = self.progress_shown;
            self.progress_to = target;
            self.progress_at = now;
        }
        let t = ((now - self.progress_at) / PROGRESS_DURATION) as f32;
        self.progress_shown = if t >= 1.0 {
            self.progress_to
        } else {
            ctx.request_repaint();
            self.progress_from + (self.progress_to - self.progress_from) * (1.0 - (1.0 - t).powi(3))
        };
    }

    fn on_removed(&mut self, now: f64) {
        if self.tutorial > 0 {
            sounds::pop(0);
            if self.level.remaining() == 0 {
                self.tutorial_end_at = Some(now + 0.52);
            } else if self.tutorial <= 2 {
                self.set_tutorial_step(2);
            } else if self.tutorial == 3 {
                self.set_tutorial_step(4);
            }
            return;
        }

        let elapsed = self.clock.elapsed();
        self.combo = if elapsed - self.last_remove_at < 1.6 { self.combo + 1 } else { 0 };
        self.last_remove_at = elapsed;
        self.s.stats.arrows_out += 1;
        self.s.stats.best_combo = self.s.stats.best_combo.max(self.combo + 1);
        if self.level.remaining() == 0 {
            self.win(now);
        } else {
            sounds::pop(self.combo);
            if self.combo >= 2 {
                self.board.show_combo(self.combo + 1, now);
            }
        }
    }

    fn on_blocked(&mut self, now: f64) {
        sounds::error();
        if self.tutorial > 0 {
            if self.tutorial == 2 {
                self.set_tutorial_step(3);
            }
            return;
        }

        self.errors += 1;
        self.combo = 0;
        self.s.stats.mistakes += 1;
        if !self.s.zen {
            self.lives -= 1;
        }
        if self.s.zen || self.lives > 0 {
            return;
        }
        self.finished = true;
        self.clock.stop();
        self.s.stats.play_seconds += self.clock.elapsed();
        self.board.input_enabled = false;
        self.pending_card = Some((now + 0.45, Card::Fail));
    }

    fn win(&mut self, now: f64) {
        self.finished = true;
        self.clock.stop();
        self.board.input_enabled = false;
        sounds::win();

        let stars = if self.errors == 0 { 3 } else if self.errors <= 2 { 2 } else { 1 };
        let (diff, number) = (self.s.difficulty, self.level_number);
        let elapsed = self.clock.elapsed();
        self.win_stars = stars;
        self.s.stats.wins += 1;
        self.s.stats.play_seconds += elapsed;
        if self.errors == 0 {
            self.s.stats.perfect += 1;
        }
        let err = match self.errors {
            0 => t("sans aucune erreur", "with no mistakes").to_owned(),
            1 => t("1 erreur", "1 mistake").to_owned(),
            n => format!("{n} {}", t("erreurs", "mistakes")),
        };
        // Animations complètes : la carte attend la fin de l'onde et du tour du plateau.
        let delay = if self.s.reduced_motion { 0.52 } else { 1.3 };
        if self.daily {
            // Défi du jour : seule la première réussite de la journée fait avancer la série.
            let today = self.today;
            let d = &mut self.s.daily;
            if d.last_day != today {
                d.streak = if d.last_day == today - 1 { d.streak + 1 } else { 1 };
                d.best_streak = d.best_streak.max(d.streak);
                d.done += 1;
                d.last_day = today;
                d.stars = stars;
                d.time = elapsed;
            } else {
                d.stars = d.stars.max(stars);
                d.time = d.time.min(elapsed);
            }
            let streak = d.streak;
            self.s.save();
            let days = if streak == 1 { t("1 jour", "1 day").to_owned() } else { format!("{streak} {}", t("jours", "days")) };
            self.win_lines = [
                format!("{} {} {} {}, {err}", t("Défi du", "Challenge of"), self.date_text(), t("en", "in"), format_time(elapsed)),
                format!("{} {days}", t("Série :", "Streak:")),
            ];
            self.pending_card = Some((now + delay, Card::Win));
            self.confetti = Some(Confetti::new(today, now));
            return;
        }
        self.s.total_stars += stars;
        self.s.levels[diff] = number + 1;
        self.s.unlocked[diff] = self.s.unlocked[diff].max(number + 1);
        let record = match self.s.record(diff, number) {
            Some(r) => LevelRecord { stars: r.stars.max(stars), time: r.time.min(elapsed) },
            None => LevelRecord { stars, time: elapsed },
        };
        self.s.records.insert(self.s.record_key(diff, number), record);
        self.s.current = None;
        self.s.save();

        self.win_lines = [
            format!("{} {number} {} {}, {err}", t("Niveau", "Level"), t("en", "in"), format_time(elapsed)),
            format!("{} {}", self.s.total_stars, t("étoiles au total", "stars in total")),
        ];
        self.pending_card = Some((now + delay, Card::Win));
        self.confetti = Some(Confetti::new(number * 31 + diff as i32, now));
    }

    /// Annule la dernière erreur : la vie et l'étoile sont rendues. Une seule fois par niveau.
    fn undo(&mut self) {
        if self.tutorial > 0 || self.undo_used || self.errors == 0 {
            return;
        }
        let failed = self.finished && self.level.remaining() > 0;
        if self.finished && !failed {
            return;
        }
        self.errors -= 1;
        self.undo_used = true;
        if !self.s.zen {
            self.lives = (self.lives + 1).min(3);
        }
        if failed {
            self.finished = false;
            self.board.input_enabled = true;
            self.card = Card::None;
            self.pending_card = None;
            self.clock.start();
        }
        sounds::pop(0);
    }

    fn undo_available(&self) -> bool {
        self.tutorial == 0 && !self.undo_used && self.errors > 0 && !self.finished
    }

    fn save_progress(&mut self) {
        self.remember_zoom();
        // Pendant le défi du jour, la sauvegarde de la partie normale n'est pas touchée.
        if self.tutorial == 0 && !self.finished && !self.daily {
            let removed: Vec<usize> = self.level.arrows.iter().filter(|a| a.removed).map(|a| a.id).collect();
            self.s.current = (!removed.is_empty() || self.errors > 0).then(|| SavedGame {
                gen_version: game::GEN_VERSION,
                difficulty: self.s.difficulty,
                speed: self.s.speed_for(self.s.difficulty),
                level: self.level_number,
                removed,
                errors: self.errors,
                lives: self.lives,
                elapsed: self.clock.elapsed(),
                undo_used: self.undo_used,
            });
        }
        self.s.save();
    }

    fn resume_clock(&mut self) {
        if !self.finished && self.tutorial == 0 && !self.paused {
            self.clock.start();
        }
    }

    // ---------- Tutoriel ----------

    fn start_tutorial(&mut self) {
        self.remember_zoom();
        self.card = Card::None;
        self.pending_card = None;
        self.confetti = None;
        self.tutorial_end_at = None;
        self.paused = false;
        self.level = game::create_tutorial();
        self.lives = 3;
        self.errors = 0;
        self.combo = 0;
        self.finished = false;
        self.undo_used = false;
        self.clock.reset();
        self.board.set_level(&self.level);
        self.board.top_inset = 70.0;
        self.board.input_enabled = true;
        self.progress_to = -1.0;
        self.set_tutorial_step(1);
    }

    fn first(&self, free: bool) -> Option<usize> {
        (0..self.level.arrows.len()).find(|&i| !self.level.arrows[i].removed && self.level.is_free(i) == free)
    }

    fn set_tutorial_step(&mut self, step: u8) {
        let mut step = step;
        let mut coach = None;
        if step == 1 {
            coach = self.first(true);
        }
        if step == 2 {
            coach = self.first(false);
            if coach.is_none() {
                step = 3; // plus aucune flèche bloquée à montrer
            }
        }
        self.tutorial = step;
        self.board.coach = coach;
    }

    fn tutorial_text(&self) -> (String, &'static str) {
        let chip = if self.tutorial <= 3 { format!("{} / 3", self.tutorial) } else { t("Bravo", "Well done").to_owned() };
        let text = match self.tutorial {
            1 => t(
                "Cliquez sur la flèche qui clignote : sa voie est libre, elle sort du plateau.",
                "Click the blinking arrow: its way is clear, so it leaves the board.",
            ),
            2 => t(
                "Cette flèche-ci est bloquée par une autre. Cliquez-la pour voir ce qui se passe.",
                "This one is blocked by another arrow. Click it to see what happens.",
            ),
            3 => t(
                "Maintenez le clic droit sur une flèche pour voir sa trajectoire.",
                "Hold the right mouse button on an arrow to see its path.",
            ),
            _ => t("À vous de jouer : videz le plateau !", "Your turn: clear the board!"),
        };
        (chip, text)
    }

    fn finish_tutorial(&mut self) {
        self.s.tutorial_done = true;
        self.tutorial = 0;
        self.board.coach = None;
        self.s.save();
        self.load_level(true);
    }

    // ---------- Actions ----------

    fn apply(&mut self, action: Action, ctx: &egui::Context, now: f64) {
        match action {
            Action::TogglePause => {
                if self.paused {
                    self.paused = false;
                    self.resumed_at = now;
                    self.board.input_enabled = true;
                    self.resume_clock();
                    sounds::pop(2);
                } else if self.card == Card::None && self.pending_card.is_none() && !self.finished && self.tutorial == 0 {
                    self.paused = true;
                    self.pause_at = now;
                    self.board.input_enabled = false;
                    self.clock.stop();
                    sounds::pop(0);
                }
            }
            Action::Daily => {
                if self.daily {
                    self.leave_daily();
                } else {
                    self.enter_daily();
                }
            }
            Action::OpenStats => {
                if matches!(self.card, Card::None | Card::Levels) && self.pending_card.is_none() {
                    self.card = Card::Stats;
                    self.clock.stop();
                }
            }
            Action::CloseStats => {
                self.card = Card::None;
                self.resume_clock();
            }
            Action::Hint => {
                if !self.finished && self.board.show_hint(&self.level, now) && self.tutorial == 0 {
                    self.s.stats.hints += 1;
                }
            }
            Action::Restart => {
                if self.tutorial > 0 {
                    self.start_tutorial();
                } else {
                    self.load_level(false);
                }
            }
            Action::NextLevel => {
                // Défi réussi : retour à la partie normale. Défi raté : nouvel essai.
                if self.daily && self.level.remaining() == 0 {
                    self.leave_daily();
                } else {
                    self.load_level(false);
                }
            }
            Action::Undo => self.undo(),
            Action::OpenOptions => {
                if !self.finished {
                    self.card = Card::Options;
                    self.clock.stop();
                }
            }
            Action::CloseOptions => {
                self.card = Card::None;
                self.s.save();
                self.resume_clock();
            }
            Action::SetTheme(id) => {
                if id != self.s.theme_id() {
                    self.theme = Theme::new(id);
                    self.s.theme = id as i32;
                    self.s.dark = self.theme.dark;
                }
            }
            Action::SetZen(zen) => {
                if zen != self.s.zen {
                    self.s.zen = zen;
                    self.lives = 3;
                }
            }
            Action::SetColored(on) => {
                self.s.colored = on;
                self.board.colored = on;
            }
            Action::SetSound(on) => {
                self.s.sound = on;
                sounds::set_enabled(on);
            }
            Action::SetLanguage(choice) => {
                self.s.language = ["", "fr", "en"][choice.min(2)].to_owned();
                lang::apply(&self.s.language);
            }
            Action::SetReducedMotion(on) => {
                self.s.reduced_motion = on;
                self.board.effects = !on;
            }
            Action::SetFreeAid(level) => {
                self.s.freed_halo = level >= 1;
                self.s.highlight_free = level >= 2;
                self.board.freed_halo = self.s.freed_halo;
                self.board.breathe = self.s.highlight_free;
            }
            Action::SetSoundSet(kind) => {
                self.s.sound_set = kind;
                sounds::set_kind(kind);
                sounds::pop(2); // pour entendre tout de suite le son choisi
            }
            Action::SetMinZoom(min) => {
                self.s.min_zoom = min as f64;
                self.s.zoom = self.s.zoom.max(min as f64);
                self.board.set_min_zoom(min);
            }
            Action::SetDifficulty(diff) => {
                if diff != self.s.difficulty {
                    self.s.difficulty = diff;
                    self.reload_from_options();
                }
            }
            Action::SetSpeed(speed) => {
                if speed != self.s.progress_speed {
                    self.s.progress_speed = speed;
                    // Le niveau en cours n'est recréé que s'il dépend du rythme.
                    if self.s.difficulty == 0 {
                        self.reload_from_options();
                    }
                }
            }
            Action::PrevLevel => {
                let diff = self.s.difficulty;
                if self.s.levels[diff] > 1 {
                    self.s.levels[diff] -= 1;
                    self.reload_from_options();
                }
            }
            Action::SkipLevel => {
                let diff = self.s.difficulty;
                self.s.levels[diff] += 1;
                self.reload_from_options();
            }
            Action::OpenLevels => {
                if self.card == Card::None && self.pending_card.is_none() {
                    self.levels_diff = self.s.difficulty;
                    self.levels_page = if self.tutorial > 0 { 0 } else { (self.level_number - 1) / PAGE_SIZE };
                    self.card = Card::Levels;
                    self.clock.stop();
                }
            }
            Action::CloseLevels => {
                self.card = Card::None;
                self.resume_clock();
            }
            Action::LevelsDifficulty(diff) => {
                if diff != self.levels_diff {
                    self.levels_diff = diff;
                    self.levels_page = (self.s.levels[diff] - 1) / PAGE_SIZE;
                }
            }
            Action::LevelsPage(delta) => {
                let page = self.levels_page + delta;
                if page >= 0 && page * PAGE_SIZE + 1 <= self.s.unlocked[self.levels_diff] {
                    self.levels_page = page;
                }
            }
            Action::PickLevel(number) => {
                if number <= self.s.unlocked[self.levels_diff] {
                    self.daily = false;
                    self.s.difficulty = self.levels_diff;
                    self.s.levels[self.levels_diff] = number;
                    self.load_level(false);
                }
            }
            Action::SkipTutorial => {
                if self.tutorial > 0 {
                    self.finish_tutorial();
                }
            }
            Action::ReplayTutorial => {
                if self.tutorial == 0 {
                    self.save_progress(); // la partie en cours sera reprise après le tutoriel
                }
                self.daily = false;
                self.start_tutorial();
            }
            Action::ToggleFullscreen => self.set_fullscreen(ctx, !self.fullscreen, now),
            Action::ExitFullscreen => self.set_fullscreen(ctx, false, now),
        }
    }

    fn reload_from_options(&mut self) {
        self.daily = false; // changer de difficulté ou de niveau ramène à la partie normale
        self.load_level(false);
        self.card = Card::Options;
        self.clock.stop();
    }

    fn keys(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let panel = matches!(self.card, Card::Options | Card::Levels | Card::Stats);
        let win = self.card == Card::Win;
        let fail = self.card == Card::Fail;
        ctx.input(|i| {
            if i.key_pressed(Key::F11) {
                actions.push(Action::ToggleFullscreen);
            }
            if self.paused {
                // En pause, le clavier ne sert qu'à reprendre.
                if i.key_pressed(Key::P) || i.key_pressed(Key::Space) || i.key_pressed(Key::Enter) || i.key_pressed(Key::Escape) {
                    actions.push(Action::TogglePause);
                }
                return;
            }
            if i.key_pressed(Key::P) && !panel && !win && !fail {
                actions.push(Action::TogglePause);
            }
            if i.key_pressed(Key::Escape) && self.card == Card::None && self.fullscreen {
                actions.push(Action::ExitFullscreen);
            }
            if i.modifiers.ctrl && i.key_pressed(Key::Z) && !panel {
                actions.push(Action::Undo);
            }
            if (i.key_pressed(Key::Enter) || i.key_pressed(Key::Space)) && (win || fail) {
                actions.push(Action::NextLevel);
            }
            if i.key_pressed(Key::H) && !panel && !self.finished {
                actions.push(Action::Hint);
            }
            if i.key_pressed(Key::R) && !panel && !win {
                actions.push(Action::Restart);
            }
            if i.key_pressed(Key::O) && !panel && !self.finished {
                actions.push(Action::OpenOptions);
            }
            if i.key_pressed(Key::N) && !panel && !win && !fail {
                actions.push(Action::OpenLevels);
            }
            if i.key_pressed(Key::D) && !panel && !win && !fail && self.tutorial == 0 {
                actions.push(Action::Daily);
            }
            if i.key_pressed(Key::S) && !i.modifiers.ctrl && !panel && !win && !fail {
                actions.push(Action::OpenStats);
            }
        });
        if !panel && ctx.input(|i| i.key_pressed(Key::Num0) || i.key_pressed(Key::Home)) {
            self.board.reset_view();
        }
    }

    // ---------- Fenêtre : taille, position, plein écran ----------

    fn set_fullscreen(&mut self, ctx: &egui::Context, on: bool, now: f64) {
        if on == self.fullscreen {
            return;
        }
        if on {
            self.was_maximized = self.maximized_now;
        }
        self.fullscreen = on;
        self.fullscreen_changed_at = now;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(on));
    }

    /// Retient la position et la taille de la fenêtre tant qu'elle n'est ni agrandie ni en plein écran.
    fn track_window(&mut self, ctx: &egui::Context, now: f64) {
        let (inner, outer, maximized, fullscreen, minimized) = ctx.input(|i| {
            let v = i.viewport();
            (
                v.inner_rect,
                v.outer_rect,
                v.maximized.unwrap_or(false),
                v.fullscreen.unwrap_or(false),
                v.minimized.unwrap_or(false),
            )
        });
        if !self.fullscreen && !fullscreen {
            self.maximized_now = maximized;
        }
        if self.fullscreen || fullscreen || maximized || minimized || now - self.fullscreen_changed_at < 1.0 {
            return;
        }
        if let (Some(inner), Some(outer)) = (inner, outer) {
            if inner.width() >= 300.0 && inner.height() >= 200.0 {
                self.normal = Some(WindowPlacement {
                    x: outer.min.x as f64,
                    y: outer.min.y as f64,
                    w: inner.width() as f64,
                    h: inner.height() as f64,
                    maximized: false,
                    fullscreen: false,
                });
            }
        }
    }

    fn save_window(&mut self) {
        if let Some(mut n) = self.normal.clone() {
            n.maximized = if self.fullscreen { self.was_maximized } else { self.maximized_now };
            n.fullscreen = self.fullscreen;
            self.s.window = Some(n);
        }
    }

    // ---------- Affichage ----------

    fn top_bar(&self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let th = &self.theme;
        let rect = ui.max_rect();
        let painter = ui.painter().clone();
        painter.rect_filled(Rect::from_min_max(pos2(rect.left(), rect.bottom() - 1.0), rect.max), 0.0, th.line);
        // Progression du niveau : part des flèches déjà sorties, sur le bord inférieur de la barre
        let progress_right = rect.left() + rect.width() * self.progress_shown;
        painter.rect_filled(
            Rect::from_min_max(pos2(rect.left(), rect.bottom() - 4.0), pos2(progress_right, rect.bottom())),
            0.0,
            th.accent,
        );
        let content = Rect::from_min_max(rect.min + vec2(22.0, 12.0), rect.max - vec2(22.0, 13.0));
        let layout = |text: &str, font: FontId, color: Color32| painter.layout_no_wrap(text.to_owned(), font, color);

        // À gauche : niveau (cliquable, ouvre la sélection) et sous-titre
        let title_text = if self.tutorial > 0 {
            t("Tutoriel", "Tutorial").to_owned()
        } else if self.daily {
            t("Défi du jour", "Daily challenge").to_owned()
        } else {
            format!("{} {}", t("Niveau", "Level"), self.level_number)
        };
        let title = layout(&title_text, semibold(21.0), th.text);
        let sub_text = if self.tutorial > 0 {
            t("Trois étapes pour apprendre les règles", "Three steps to learn the rules").to_owned()
        } else if self.daily {
            format!("{}  ·  {}", self.date_text(), lang::name(self.level.shape_name))
        } else if self.s.difficulty == 0 {
            let speed = lang::name(game::SPEED_NAMES[self.s.progress_speed]).to_lowercase();
            let pace = if lang::english() { format!("{speed} pace") } else { format!("progression {speed}") };
            format!("{}  ·  {}  ·  {pace}", lang::name(self.level.difficulty_name), lang::name(self.level.shape_name))
        } else {
            format!("{}  ·  {}", lang::name(self.level.difficulty_name), lang::name(self.level.shape_name))
        };
        let sub = layout(&sub_text, regular(12.5), th.subtext);
        let chevron = layout(ICON_CHEVRON, icons(11.0), th.subtext);
        let top = content.center().y - (title.size().y + sub.size().y) / 2.0;
        let title_size = title.size();
        let title_rect = Rect::from_min_size(
            pos2(content.left() - 8.0, top - 2.0),
            vec2(title_size.x + 8.0 + chevron.size().x + 16.0, title_size.y + 4.0),
        );
        let title_response = ui
            .interact(title_rect, ui.scope_id().with("titre"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(t("Choisir un niveau (N)", "Choose a level (N)"));
        if title_response.hovered() {
            painter.rect_filled(title_rect, 8.0, th.button);
        }
        if title_response.clicked() {
            actions.push(Action::OpenLevels);
        }
        painter.galley(pos2(content.left(), top), title, th.text);
        painter.galley(
            pos2(content.left() + title_size.x + 8.0, top + (title_size.y - chevron.size().y) / 2.0 + 2.0),
            chevron,
            th.subtext,
        );
        painter.galley(pos2(content.left(), top + title_size.y), sub, th.subtext);

        // Au centre : vies, flèches restantes, temps
        let hearts = !self.s.zen && self.tutorial == 0;
        let remaining = layout(&self.level.remaining().to_string(), semibold(18.0), th.text);
        let remaining_label = layout(t("flèches", "arrows"), regular(11.0), th.subtext);
        let time = layout(&format_time(self.clock.elapsed()), semibold(18.0), th.text);
        let time_label = layout(t("temps", "time"), regular(11.0), th.subtext);
        let mode = layout(if self.tutorial > 0 { t("Entraînement", "Practice") } else { t("Mode zen", "Zen mode") }, regular(14.0), th.subtext);
        let heart_w = layout(ICON_HEART, icons(20.0), th.error).size().x + 4.0;
        let first_w = if hearts { heart_w * 3.0 } else { mode.size().x };
        let rem_w = remaining.size().x.max(remaining_label.size().x);
        let time_w = time.size().x.max(time_label.size().x);
        let mut x = content.center().x - (first_w + 26.0 + rem_w + 26.0 + time_w) / 2.0;
        let cy = content.center().y;

        if hearts {
            for i in 0..3 {
                let color = if self.lives > i { th.error } else { th.button_hover };
                painter.text(pos2(x + heart_w * (i as f32 + 0.5), cy), Align2::CENTER_CENTER, ICON_HEART, icons(20.0), color);
            }
        } else {
            painter.galley(pos2(x, cy - mode.size().y / 2.0), mode, th.subtext);
        }
        x += first_w + 26.0;
        let stack = |x: f32, w: f32, a: Arc<egui::Galley>, b: Arc<egui::Galley>| {
            let top = cy - (a.size().y + b.size().y) / 2.0;
            let ah = a.size().y;
            painter.galley(pos2(x + (w - a.size().x) / 2.0, top), a, th.text);
            painter.galley(pos2(x + (w - b.size().x) / 2.0, top + ah), b, th.subtext);
        };
        stack(x, rem_w, remaining, remaining_label);
        x += rem_w + 26.0;
        stack(x, time_w, time, time_label);

        // À droite : boutons
        ui.scope_builder(UiBuilder::new().max_rect(content).layout(Layout::right_to_left(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
            if pill(ui, th, Pill::Normal, Some(ICON_OPTIONS), "Options").on_hover_text("Options (O)").clicked() {
                actions.push(Action::OpenOptions);
            }
            if pill(ui, th, Pill::Normal, Some(ICON_RESTART), t("Recommencer", "Restart"))
                .on_hover_text(t("Recommencer le niveau (R)", "Restart the level (R)"))
                .clicked()
            {
                actions.push(Action::Restart);
            }
            if pill(ui, th, Pill::Normal, Some(ICON_HINT), t("Indice", "Hint"))
                .on_hover_text(t("Montrer la flèche qui en libère le plus (H)", "Show the arrow that frees the most others (H)"))
                .clicked()
            {
                actions.push(Action::Hint);
            }
        });
    }

    /// Bandeau du tutoriel, centré en haut du plateau.
    fn tutorial_banner(&self, ui: &mut egui::Ui, board_rect: Rect, actions: &mut Vec<Action>) {
        let th = &self.theme;
        let (chip_text, text) = self.tutorial_text();
        let painter = ui.painter().clone();
        let chip = painter.layout_no_wrap(chip_text, semibold(12.0), Color32::WHITE);
        let body = painter.layout_no_wrap(text.to_owned(), regular(15.0), th.text);
        let button = pill_size(ui, Pill::Normal, None, t("Passer", "Skip"));
        let chip_size = chip.size() + vec2(18.0, 6.0);
        let width = 1.0 + 14.0 + chip_size.x + 12.0 + body.size().x + 14.0 + button.x + 14.0 + 1.0;
        let height = 1.0 + 10.0 + button.y + 10.0 + 1.0;
        let rect = Rect::from_min_size(pos2(board_rect.center().x - width / 2.0, board_rect.top() + 16.0), vec2(width, height));
        // Le bandeau absorbe les clics pour qu'ils n'atteignent pas le plateau.
        ui.interact(rect, ui.scope_id().with("bandeau"), Sense::click());
        painter.rect(rect, 14.0, th.card, Stroke::new(1.0, th.line), StrokeKind::Inside);

        let cy = rect.center().y;
        let mut x = rect.left() + 15.0;
        let chip_rect = Rect::from_min_size(pos2(x, cy - chip_size.y / 2.0), chip_size);
        painter.rect_filled(chip_rect, 10.0, th.accent);
        painter.galley(chip_rect.min + vec2(9.0, 3.0), chip, Color32::WHITE);
        x += chip_size.x + 12.0;
        let body_w = body.size().x;
        painter.galley(pos2(x, cy - body.size().y / 2.0), body, th.text);
        x += body_w + 14.0;
        let button_rect = Rect::from_min_size(pos2(x, cy - button.y / 2.0), button);
        ui.scope_builder(UiBuilder::new().max_rect(button_rect), |ui| {
            if pill(ui, th, Pill::Normal, None, t("Passer", "Skip")).clicked() {
                actions.push(Action::SkipTutorial);
            }
        });
    }

    fn card_frame(&self, margin: Margin) -> Frame {
        Frame::new().fill(self.theme.card).corner_radius(18.0).inner_margin(margin)
    }

    fn modal(&self, margin: Margin) -> egui::Modal {
        egui::Modal::new(egui::Id::unique("carte"))
            .backdrop_color(Color32::from_rgba_unmultiplied(0x0A, 0x0D, 0x1A, 0x8C))
            .frame(self.card_frame(margin))
    }

    fn win_card(&self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let th = &self.theme;
        self.modal(Margin::symmetric(44, 30)).show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let title = if self.daily { t("Défi réussi", "Challenge complete") } else { t("Niveau terminé", "Level cleared") };
            let next = if self.daily { t("Retour au jeu", "Back to the game") } else { t("Niveau suivant", "Next level") };
            let width = [
                text_width(ui, title, semibold(26.0)),
                text_width(ui, &self.win_lines[0], regular(14.5)),
                text_width(ui, &self.win_lines[1], regular(14.5)),
                178.0,
            ]
            .into_iter()
            .fold(0.0, f32::max);
            ui.set_width(width.ceil());
            ui.vertical_centered(|ui| {
                label(ui, title, semibold(26.0), th.text);
                ui.add_space(12.0);
                let (rect, _) = ui.allocate_exact_size(vec2(178.0, 56.0), Sense::hover());
                // Chaque étoile gagnée s'allume à son tour, en grossissant un peu trop avant de se poser.
                let since = (ui.input(|i| i.time) - self.win_shown_at) as f32;
                let star = |index: usize, x: f32, size: f32, on: bool| {
                    let galley = ui.painter().layout_no_wrap(ICON_STAR.to_owned(), icons(size), Color32::PLACEHOLDER);
                    let pos = pos2(rect.left() + x - galley.size().x / 2.0, rect.top());
                    ui.painter().galley(pos, galley.clone(), th.button_hover);
                    let t = (since - index as f32 * STAR_STAGGER) / STAR_POP;
                    if on && t > 0.0 {
                        let scale = ease_out_back(t.min(1.0));
                        let center = pos + galley.size() / 2.0;
                        let mut shape = egui::Shape::galley(pos, galley, th.star);
                        shape.transform(TSTransform::new(center.to_vec2() * (1.0 - scale), scale));
                        ui.painter().add(shape);
                    }
                    if on && t < 1.0 {
                        ui.ctx().request_repaint();
                    }
                };
                star(0, 28.0, 46.0, true);
                star(1, 89.0, 56.0, self.win_stars >= 2);
                star(2, 150.0, 46.0, self.win_stars >= 3);
                ui.add_space(12.0);
                label(ui, &self.win_lines[0], regular(14.5), th.subtext);
                label(ui, &self.win_lines[1], regular(14.5), th.subtext);
                ui.add_space(22.0);
                if pill(ui, th, Pill::Primary, None, next).clicked() {
                    actions.push(Action::NextLevel);
                }
            });
        });
    }

    fn fail_card(&self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let th = &self.theme;
        let message = t("Trois flèches étaient bloquées. On retente ?", "Three arrows were blocked. Try again?");
        self.modal(Margin::symmetric(44, 30)).show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.set_width(text_width(ui, message, regular(14.5)).ceil());
            ui.vertical_centered(|ui| {
                label(ui, t("Plus de vies", "Out of lives"), semibold(26.0), th.text);
                ui.add_space(10.0);
                label(ui, message, regular(14.5), th.subtext);
                ui.add_space(22.0);
                if pill(ui, th, Pill::Primary, None, t("Réessayer", "Try again")).clicked() {
                    actions.push(Action::NextLevel);
                }
                if !self.undo_used {
                    ui.add_space(10.0);
                    if pill(ui, th, Pill::Normal, None, t("Annuler la dernière erreur", "Undo the last mistake")).clicked() {
                        actions.push(Action::Undo);
                    }
                }
            });
        });
    }

    fn options_card(&self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let th = &self.theme;
        let s = &self.s;
        let response = self.modal(Margin::symmetric(34, 26)).show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.set_width(480.0);
            label(ui, "Options", semibold(24.0), th.text);

            // Les réglages défilent quand la fenêtre est trop basse pour la carte entière
            // (hauteur minimale de la fenêtre : 640) ; le titre et le pied restent en place.
            let room = (ctx.content_rect().height() - 164.0).max(200.0);
            egui::ScrollArea::vertical().max_height(room).auto_shrink([false, true]).show(ui, |ui| {
                // Deux réglages courts par ligne, pour que la carte tienne dans la fenêtre.
                // `left_width` : largeur de la colonne de gauche ; celle de droite prend le reste.
                let pair = |ui: &mut egui::Ui, left_width: f32, left: (&str, &[(&str, bool)]), right: (&str, &[(&str, bool)])| {
                    let mut picked = (None, None);
                    ui.horizontal_top(|ui| {
                        for (side, (title, items)) in [left, right].into_iter().enumerate() {
                            let width = if side == 0 { left_width } else { 480.0 - 14.0 - left_width };
                            ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                                ui.set_width(width);
                                section(ui, th, title);
                                let choice = segments(ui, th, items);
                                if side == 0 { picked.0 = choice } else { picked.1 = choice }
                            });
                            if side == 0 {
                                ui.add_space(14.0);
                            }
                        }
                    });
                    picked
                };
                section(ui, th, t("THÈME", "THEME"));
                let themes: Vec<(&str, bool)> =
                    THEME_NAMES.iter().enumerate().map(|(i, (fr, en))| (t(fr, en), i == s.theme_id())).collect();
                if let Some(i) = segments(ui, th, &themes) {
                    actions.push(Action::SetTheme(i));
                }
                let (language, sound) = pair(
                    ui,
                    232.0,
                    (
                        t("LANGUE", "LANGUAGE"),
                        &[("Auto", s.language != "fr" && s.language != "en"), ("Français", s.language == "fr"), ("English", s.language == "en")],
                    ),
                    (t("SONS", "SOUND"), &[(t("Activés", "On"), s.sound), (t("Coupés", "Off"), !s.sound)]),
                );
                if let Some(i) = language {
                    actions.push(Action::SetLanguage(i));
                }
                if let Some(i) = sound {
                    actions.push(Action::SetSound(i == 0));
                }
                let (zen, motion) = pair(
                    ui,
                    262.0,
                    (
                        t("FLÈCHE BLOQUÉE", "BLOCKED ARROW"),
                        &[(t("3 vies par niveau", "3 lives per level"), !s.zen), (t("Zen, sans vies", "Zen, no lives"), s.zen)],
                    ),
                    ("ANIMATIONS", &[(t("Complètes", "Full"), !s.reduced_motion), (t("Réduites", "Reduced"), s.reduced_motion)]),
                );
                if let Some(i) = zen {
                    actions.push(Action::SetZen(i == 1));
                }
                if let Some(i) = motion {
                    actions.push(Action::SetReducedMotion(i == 1));
                }
                section(ui, th, t("DIFFICULTÉ", "DIFFICULTY"));
                if let Some(i) = segments(ui, th, &difficulty_items(s.difficulty)) {
                    actions.push(Action::SetDifficulty(i));
                }
                let speeds: Vec<(&str, bool)> =
                    game::SPEED_NAMES.iter().enumerate().map(|(i, n)| (lang::name(n), i == s.progress_speed)).collect();
                let (speed, free) = pair(
                    ui,
                    230.0,
                    (t("RYTHME DU MODE PROGRESSIF", "PACE OF PROGRESSIVE MODE"), &speeds),
                    (
                        t("AIDE : FLÈCHES LIBÉRÉES", "AID: FREED ARROWS"),
                        &[
                            (t("Aucune", "None"), !s.freed_halo && !s.highlight_free),
                            (t("Brève", "Brief"), s.freed_halo && !s.highlight_free),
                            (t("Continue", "Continuous"), s.highlight_free),
                        ],
                    ),
                );
                if let Some(i) = speed {
                    actions.push(Action::SetSpeed(i));
                }
                if let Some(i) = free {
                    actions.push(Action::SetFreeAid(i));
                }
                section(ui, th, t("NIVEAU", "LEVEL"));
                ui.horizontal(|ui| {
                    if pill(ui, th, Pill::Normal, None, t("◀  Précédent", "◀  Previous")).clicked() {
                        actions.push(Action::PrevLevel);
                    }
                    ui.add_space(16.0);
                    label(ui, &format!("{} {}", t("Niveau", "Level"), s.levels[s.difficulty]), semibold(15.0), th.text);
                    ui.add_space(16.0);
                    if pill(ui, th, Pill::Normal, None, t("Suivant  ▶", "Next  ▶")).clicked() {
                        actions.push(Action::SkipLevel);
                    }
                });
                section(ui, th, t("SON DES FLÈCHES", "ARROW SOUND"));
                let sets: Vec<(&str, bool)> =
                    sounds::SET_NAMES.iter().enumerate().map(|(i, (fr, en))| (t(fr, en), i == s.sound_set)).collect();
                if let Some(i) = segments(ui, th, &sets) {
                    actions.push(Action::SetSoundSet(i));
                }
                let current = MIN_ZOOMS.iter().position(|(_, _, z)| (*z as f64 - s.min_zoom).abs() < 0.01);
                let items: Vec<(&str, bool)> = MIN_ZOOMS.iter().enumerate().map(|(i, (fr, en, _))| (t(fr, en), current == Some(i))).collect();
                let (arrows, zoom) = pair(
                    ui,
                    200.0,
                    (t("FLÈCHES", "ARROWS"), &[(t("Colorées", "Coloured"), s.colored), (t("Une couleur", "One colour"), !s.colored)]),
                    (t("ZOOM ARRIÈRE MAXIMAL (MOLETTE)", "MAXIMUM ZOOM OUT (WHEEL)"), &items),
                );
                if let Some(i) = arrows {
                    actions.push(Action::SetColored(i == 0));
                }
                if let Some(i) = zoom {
                    actions.push(Action::SetMinZoom(MIN_ZOOMS[i].2));
                }
            });
            ui.add_space(14.0);
            let footer = ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if pill(ui, th, Pill::Primary, None, t("Fermer", "Close")).clicked() {
                    actions.push(Action::CloseOptions);
                }
                ui.add_space(10.0);
                if pill(ui, th, Pill::Normal, None, t("Revoir le tutoriel", "Replay the tutorial")).clicked() {
                    actions.push(Action::ReplayTutorial);
                }
            });
            ui.painter().text(
                pos2(ui.max_rect().left(), footer.response.rect.center().y),
                Align2::LEFT_CENTER,
                format!("MazeArrow — version {VERSION}"),
                regular(12.5),
                th.subtext,
            );
        });
        if response.should_close() {
            actions.push(Action::CloseOptions);
        }
    }

    /// Pause : un voile cache le plateau, et le symbole pause surgit au centre dans un disque
    /// entouré d'ondes qui s'élargissent. Un clic n'importe où reprend la partie.
    fn pause_veil(&self, ui: &mut egui::Ui, rect: Rect, now: f64, actions: &mut Vec<Action>) {
        const IN: f64 = 0.32;
        const OUT: f64 = 0.2;
        // Présence du voile : 0 = absent, 1 = complet. Il s'efface en douceur à la reprise.
        let shown = if self.paused {
            ((now - self.pause_at) / IN).clamp(0.0, 1.0) as f32
        } else {
            1.0 - ((now - self.resumed_at) / OUT).clamp(0.0, 1.0) as f32
        };
        if shown <= 0.0 {
            return;
        }
        ui.ctx().request_repaint();
        let th = &self.theme;
        let painter = ui.painter_at(rect);
        let fade = |c: Color32, a: f32| Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (255.0 * a.clamp(0.0, 1.0)) as u8);
        painter.rect_filled(rect, 0.0, fade(th.bg, 0.97 * shown));

        let center = rect.center() - vec2(0.0, 24.0);
        let pop = if self.paused { ease_out_back(shown) } else { shown };
        let radius = 62.0 * pop;
        if self.paused {
            // Ondes : deux anneaux qui partent du disque et s'effacent en s'élargissant.
            for k in 0..2 {
                let phase = ((now - self.pause_at) * 0.55 + k as f64 * 0.5).fract() as f32;
                let ring = fade(th.accent, 0.45 * (1.0 - phase) * shown);
                painter.circle_stroke(center, radius + 70.0 * phase, Stroke::new(3.0, ring));
            }
        }
        painter.circle_filled(center, radius, fade(th.accent, shown));
        // Symbole pause : deux barres aux bouts arrondis.
        let (bar_w, bar_h, gap) = (15.0 * pop, 48.0 * pop, 16.0 * pop);
        for side in [-1.0, 1.0] {
            let bar = Rect::from_center_size(center + vec2(side * (gap + bar_w) / 2.0, 0.0), vec2(bar_w, bar_h));
            painter.rect_filled(bar, bar_w / 2.0, fade(Color32::WHITE, shown));
        }
        painter.text(
            center + vec2(0.0, 104.0),
            Align2::CENTER_CENTER,
            "Pause",
            semibold(28.0),
            fade(th.text, shown),
        );
        painter.text(
            center + vec2(0.0, 136.0),
            Align2::CENTER_CENTER,
            t("Cliquez ou appuyez sur P pour reprendre", "Click or press P to resume"),
            regular(14.0),
            fade(th.subtext, shown),
        );
        if self.paused && ui.interact(rect, ui.scope_id().with("pause"), Sense::click()).clicked() {
            actions.push(Action::TogglePause);
        }
    }

    /// Carte des statistiques : résultats par difficulté (tirés des records), défi du jour, et
    /// compteurs de jeu tenus depuis la version 1.10.0.
    fn stats_card(&self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let th = &self.theme;
        let s = &self.s;
        let response = self.modal(Margin::symmetric(34, 26)).show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.set_width(400.0);
            label(ui, t("Statistiques", "Statistics"), semibold(24.0), th.text);
            let row = |ui: &mut egui::Ui, name: &str, value: String| {
                let (rect, _) = ui.allocate_exact_size(vec2(400.0, 23.0), Sense::hover());
                let p = ui.painter();
                p.text(rect.left_center(), Align2::LEFT_CENTER, name, regular(14.0), th.subtext);
                p.text(rect.right_center(), Align2::RIGHT_CENTER, value, semibold(14.0), th.text);
            };

            section(ui, th, t("NIVEAUX TERMINÉS ET ÉTOILES", "LEVELS CLEARED AND STARS"));
            let (mut all_levels, mut all_stars) = (0, 0);
            for (diff, name) in game::DIFFICULTY_NAMES.iter().enumerate() {
                // La difficulté progressive tient un jeu de records par rythme : on les additionne.
                let prefixes: &[&str] = if diff == 0 { &["0-", "0n-", "0r-"] } else { &[] };
                let own = format!("{diff}-");
                let mine = |k: &str| if diff == 0 { prefixes.iter().any(|p| k.starts_with(p)) } else { k.starts_with(&own) };
                let records: Vec<&LevelRecord> = s.records.iter().filter(|(k, _)| mine(k)).map(|(_, r)| r).collect();
                let stars: i32 = records.iter().map(|r| r.stars).sum();
                all_levels += records.len();
                all_stars += stars;
                row(ui, lang::name(name), format!("{}  ·  {}", records.len(), stars_text(stars)));
            }
            row(ui, "Total", format!("{all_levels}  ·  {}", stars_text(all_stars)));

            section(ui, th, t("DÉFI DU JOUR", "DAILY CHALLENGE"));
            row(ui, t("Défis réussis", "Challenges completed"), s.daily.done.to_string());
            row(ui, t("Série en cours", "Current streak"), self.streak().to_string());
            row(ui, t("Meilleure série", "Best streak"), s.daily.best_streak.to_string());

            section(ui, th, t("DEPUIS LA VERSION 1.10", "SINCE VERSION 1.10"));
            row(ui, t("Parties gagnées", "Games won"), s.stats.wins.to_string());
            row(ui, t("Dont sans aucune erreur", "Of which with no mistakes"), s.stats.perfect.to_string());
            row(ui, t("Flèches sorties", "Arrows sent out"), s.stats.arrows_out.to_string());
            row(ui, t("Flèches bloquées", "Blocked arrows"), s.stats.mistakes.to_string());
            row(ui, t("Meilleur enchaînement", "Best combo"), format!("×{}", s.stats.best_combo));
            row(ui, t("Indices demandés", "Hints asked"), s.stats.hints.to_string());
            row(ui, t("Temps de jeu", "Time played"), format_time(s.stats.play_seconds));

            ui.add_space(16.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if pill(ui, th, Pill::Primary, None, t("Fermer", "Close")).clicked() {
                    actions.push(Action::CloseStats);
                }
            });
        });
        if response.should_close() {
            actions.push(Action::CloseStats);
        }
    }

    fn levels_summary(&self) -> String {
        let prefix = self.s.record_prefix(self.levels_diff);
        let records: Vec<&LevelRecord> =
            self.s.records.iter().filter(|(k, _)| k.starts_with(&prefix)).map(|(_, r)| r).collect();
        let stars: i32 = records.iter().map(|r| r.stars).sum();
        let done = if records.len() == 1 {
            t("1 niveau terminé", "1 level cleared").to_owned()
        } else {
            format!("{} {}", records.len(), t("niveaux terminés", "levels cleared"))
        };
        let total = stars_text(stars);
        format!("{done}  ·  {total}")
    }

    fn describe_level(&self, number: i32) -> String {
        if number > self.s.unlocked[self.levels_diff] {
            return format!("{} {number}  ·  {}", t("Niveau", "Level"), t("verrouillé", "locked"));
        }
        match self.s.record(self.levels_diff, number) {
            None => format!("{} {number}  ·  {}", t("Niveau", "Level"), t("pas encore terminé", "not cleared yet")),
            Some(r) => {
                format!(
                    "{} {number}  ·  {}  ·  {} {}",
                    t("Niveau", "Level"),
                    stars_text(r.stars),
                    t("meilleur temps", "best time"),
                    format_time(r.time)
                )
            }
        }
    }

    /// Écran de sélection : une grille de 50 niveaux par page, avec les étoiles obtenues.
    fn levels_card(&self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let th = &self.theme;
        let diff = self.levels_diff;
        let unlocked = self.s.unlocked[diff];
        let first = self.levels_page * PAGE_SIZE + 1;
        let current = if self.tutorial == 0 && diff == self.s.difficulty { self.level_number } else { 0 };

        let response = self.modal(Margin::symmetric(34, 26)).show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.set_width(594.0);
            label(ui, t("Niveaux", "Levels"), semibold(24.0), th.text);
            section(ui, th, t("DIFFICULTÉ", "DIFFICULTY"));
            if let Some(i) = segments(ui, th, &difficulty_items(diff)) {
                actions.push(Action::LevelsDifficulty(i));
            }

            ui.add_space(8.0);
            let (grid, _) = ui.allocate_exact_size(vec2(594.0, 274.0), Sense::hover());
            let painter = ui.painter().clone();
            let mut info = None;
            for k in 0..PAGE_SIZE {
                let number = first + k;
                let rect = Rect::from_min_size(
                    grid.min + vec2((k % 10) as f32 * 60.0, (k / 10) as f32 * 56.0),
                    vec2(54.0, 50.0),
                );
                let enabled = number <= unlocked;
                let response = ui.interact(
                    rect,
                    ui.scope_id().with(("tuile", number)),
                    if enabled { Sense::click() } else { Sense::hover() },
                );
                let hovered = response.hovered();
                if hovered {
                    info = Some(self.describe_level(number));
                    if enabled {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                }
                if enabled && response.clicked() {
                    actions.push(Action::PickLevel(number));
                }

                // Une case verrouillée est fondue à 40 % dans la carte.
                let fade = |c: Color32| if enabled { c } else { mix(th.card, c, 0.4) };
                let background = if hovered && enabled { th.button_hover } else { th.button };
                painter.rect_filled(rect, 8.0, fade(background));
                if number == current {
                    painter.rect_stroke(rect, 8.0, Stroke::new(2.0, th.accent), StrokeKind::Inside);
                }
                let text = painter.layout_no_wrap(number.to_string(), semibold(15.0), fade(th.text));
                let top = rect.center().y - (text.size().y + 3.0 + 10.0) / 2.0;
                let text_h = text.size().y;
                painter.galley(pos2(rect.center().x - text.size().x / 2.0, top), text, th.text);
                let stars = self.s.record(diff, number).map_or(0, |r| r.stars);
                for i in 0..3 {
                    let color = if stars > i { th.star } else { mix(background, th.subtext, 0.35) };
                    painter.text(
                        pos2(rect.center().x + (i as f32 - 1.0) * 11.0, top + text_h + 3.0),
                        Align2::CENTER_TOP,
                        ICON_STAR,
                        icons(10.0),
                        fade(color),
                    );
                }
            }

            ui.add_space(17.0);
            let footer = ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if pill(ui, th, Pill::Primary, None, t("Fermer", "Close")).clicked() {
                    actions.push(Action::CloseLevels);
                }
                ui.add_space(10.0);
                if pill(ui, th, Pill::Normal, None, t("Statistiques", "Statistics")).on_hover_text("(S)").clicked() {
                    actions.push(Action::OpenStats);
                }
                ui.add_space(16.0);
                if pill_enabled(ui, th, Pill::Normal, None, "▶", first + PAGE_SIZE <= unlocked).clicked() {
                    actions.push(Action::LevelsPage(1));
                }
                ui.add_space(12.0);
                label(ui, &format!("{first} – {}", first + PAGE_SIZE - 1), semibold(14.0), th.text);
                ui.add_space(12.0);
                if pill_enabled(ui, th, Pill::Normal, None, "◀", self.levels_page > 0).clicked() {
                    actions.push(Action::LevelsPage(-1));
                }
            });
            ui.painter().text(
                pos2(ui.max_rect().left(), footer.response.rect.center().y),
                Align2::LEFT_CENTER,
                info.unwrap_or_else(|| self.levels_summary()),
                regular(12.5),
                th.subtext,
            );
        });
        if response.should_close() {
            actions.push(Action::CloseLevels);
        }
    }

    // ---------- Parcours automatique ----------

    fn snap(&self, ctx: &egui::Context, test: &AutoTest, name: &str) {
        let path = test.dir.join(format!("{name}.png"));
        let pending = test.pending.clone();
        pending.fetch_add(1, Ordering::SeqCst);
        ctx.request_screenshot(move |image| {
            let _ = image::save_buffer(
                &path,
                image.as_raw(),
                image.width() as u32,
                image.height() as u32,
                image::ColorType::Rgba8,
            );
            pending.fetch_sub(1, Ordering::SeqCst);
        });
    }

    fn test_click(&mut self, free: bool, now: f64) {
        if let Some(id) = self.first(free) {
            match self.board.click(&mut self.level, id, now) {
                Some(BoardEvent::Removed) => self.on_removed(now),
                Some(BoardEvent::Blocked) => self.on_blocked(now),
                _ => {}
            }
        }
    }

    /// Sort `percent` % des flèches du niveau en suivant l'indice, comme le ferait un joueur.
    fn test_play_hints(&mut self, percent: usize, now: f64) {
        for _ in 0..self.level.arrows.len() * percent / 100 {
            let Some((id, _, _)) = self.level.best_hint() else { break };
            if let Some(BoardEvent::Removed) = self.board.click(&mut self.level, id, now) {
                self.on_removed(now);
            }
        }
    }

    fn autotest_tick(&mut self, ctx: &egui::Context, now: f64) {
        let Some(mut t) = self.autotest.take() else { return };
        ctx.request_repaint();
        if t.next_at < 0.0 {
            t.next_at = now + 0.7;
        }
        if now < t.next_at || t.pending.load(Ordering::SeqCst) > 0 {
            self.autotest = Some(t);
            return;
        }
        // Libellés stables : le journal est comparé à `scripts\reference\autotest.txt`.
        let b = |v: bool| if v { "True" } else { "False" };
        let mut wait = 0.15;
        let mut advance = true;
        match t.step {
            0 => {
                self.snap(ctx, &t, "0-tutoriel-etape1");
                t.log.push(format!("Tutoriel au premier lancement : étape {} (attendu 1)", self.tutorial));
            }
            1 => {
                self.test_click(true, now);
                wait = 0.7;
            }
            2 => {
                self.snap(ctx, &t, "0-tutoriel-etape2");
                t.log.push(format!("Après une flèche libre : étape {} (attendu 2)", self.tutorial));
            }
            3 => {
                self.test_click(false, now);
                wait = 0.5;
            }
            4 => {
                t.log.push(format!(
                    "Après une flèche bloquée : étape {} (attendu 3), vies={} (attendu 3)",
                    self.tutorial, self.lives
                ));
                self.apply(Action::SkipTutorial, ctx, now);
                wait = 0.5;
            }
            5 => {
                t.log.push(format!(
                    "Tutoriel passé : terminé={}, niveau {} (attendu 1)",
                    b(self.s.tutorial_done),
                    self.level_number
                ));
                self.snap(ctx, &t, "1-debut");
            }
            6 => {
                self.test_click(false, now);
                wait = 0.13;
            }
            7 => {
                self.snap(ctx, &t, "2-fleche-bloquee");
                t.log.push(format!("Flèche bloquée : vies={} (attendu 2), erreurs={} (attendu 1)", self.lives, self.errors));
                wait = 0.6;
            }
            8 => {
                self.undo();
                t.log.push(format!("Annulation : vies={} (attendu 3), erreurs={} (attendu 0)", self.lives, self.errors));
                self.test_click(false, now);
                wait = 0.5;
            }
            9 => {
                self.undo();
                t.log.push(format!(
                    "Seconde annulation refusée : vies={} (attendu 2), erreurs={} (attendu 1)",
                    self.lives, self.errors
                ));
                let (id, frees, awaited) = self.level.best_hint().map_or((-1, 0, 0), |(i, f, w)| (i as i32, f, w));
                t.log.push(format!("Meilleur indice : flèche {id}, en libère {frees}, attendue par {awaited}"));
                t.log.push(format!("Indice trouvé : {}", b(self.board.show_hint(&self.level, now))));
                wait = 0.25;
            }
            10 => self.snap(ctx, &t, "3-indice"),
            11 => {
                // Vue zoomée et poussée hors de l'écran : l'indice doit la ramener sur la flèche.
                self.board.set_view(4.0, vec2(2000.0, 1500.0));
                wait = 0.1;
            }
            12 => {
                t.log.push(format!(
                    "Vue déplacée : indice visible = {} (attendu False)",
                    b(self.board.hint_in_view(&self.level))
                ));
                self.board.show_hint(&self.level, now);
                wait = 0.6;
            }
            13 => {
                t.log.push(format!(
                    "Indice recentré : visible = {} (attendu True)",
                    b(self.board.hint_in_view(&self.level))
                ));
                self.snap(ctx, &t, "3b-indice-recentre");
            }
            14 => {
                self.board.reset_view();
                // Zoom arrière : limite basse, arrêt à la taille normale, réduction gardée au niveau suivant.
                let center = self.board.view_center();
                self.board.wheel(&self.level, -20.0, center);
                t.log.push(format!("Zoom arrière au maximum : ×{:.2} (attendu 0.40)", self.board.zoom()));
                self.board.wheel(&self.level, 20.0, center);
                t.log.push(format!("Retour par la molette : ×{:.2} (attendu 1.00, arrêt à la taille normale)", self.board.zoom()));
                self.board.wheel(&self.level, -2.0, center);
                self.remember_zoom();
                self.board.set_level(&self.level);
                t.log.push(format!("Réduction gardée au niveau suivant : ×{:.2} (attendu 0.72)", self.board.zoom()));
                self.board.reset_view();
                self.remember_zoom();
                wait = 0.1;
            }
            15 => {
                self.apply(Action::OpenOptions, ctx, now);
                self.apply(Action::SetTheme(1), ctx, now);
                wait = 0.3;
            }
            16 => self.snap(ctx, &t, "4-options-sombre"),
            17 => {
                self.apply(Action::CloseOptions, ctx, now);
                let before = self.level.remaining();
                self.test_click(true, now);
                t.log.push(format!("Flèche libre : restantes {before} -> {}", self.level.remaining()));
                wait = 0.14;
            }
            18 => {
                self.snap(ctx, &t, "5-sortie-sombre");
                t.log.push(format!("Barre de progression : {} %", (self.progress_to * 100.0 + 0.001).floor() as i32));
            }
            19 => {
                if self.level.remaining() > 0 {
                    self.test_click(true, now);
                    wait = 0.04;
                    advance = false;
                } else {
                    wait = 2.0; // onde finale et tour du plateau, puis carte et étoiles
                }
            }
            20 => {
                self.snap(ctx, &t, "6-victoire");
                t.log.push(format!(
                    "Victoire affichée : {}, niveau suivant = {}, record du niveau 1 = {} étoiles (attendu 2), débloqué = {} (attendu 2)",
                    b(self.card == Card::Win),
                    self.s.levels[0],
                    self.s.record(0, 1).map_or(0, |r| r.stars),
                    self.s.unlocked[0]
                ));
            }
            21 => {
                self.load_level(false);
                self.apply(Action::OpenLevels, ctx, now);
                wait = 0.3;
            }
            22 => {
                self.snap(ctx, &t, "6-niveaux-sombre");
                t.log.push(format!("Écran des niveaux : {}, {}", b(self.card == Card::Levels), self.levels_summary()));
            }
            23 => {
                self.apply(Action::PickLevel(1), ctx, now);
                wait = 0.2;
            }
            24 => {
                t.log.push(format!("Niveau choisi dans la grille : {} (attendu 1)", self.level_number));
                self.s.levels[0] = 2;
                self.load_level(false);
                // Captures du README : partie entamée (barre de progression) et indice affiché.
                self.test_play_hints(14, now);
                self.board.show_hint(&self.level, now);
                wait = 1.1; // le temps que les flèches sorties aient quitté l'écran
            }
            25 => self.snap(ctx, &t, "7-silhouette-sombre"),
            26 => {
                self.apply(Action::SetTheme(0), ctx, now);
                // Rythme de la difficulté progressive : un même numéro donne un niveau plus gros
                // quand le rythme monte, et le rythme lent reste celui d'origine (24 flèches).
                self.s.levels[0] = 12;
                let mut sizes = Vec::new();
                for speed in [0, 2, 1] {
                    self.apply(Action::SetSpeed(speed), ctx, now);
                    sizes.push(self.level.arrows.len());
                }
                t.log.push(format!(
                    "Niveau 12 selon le rythme : lent {} flèches (attendu 24), normal {}, rapide {}",
                    sizes[0], sizes[2], sizes[1]
                ));
                self.s.difficulty = 4;
                self.s.levels[4] = 6;
                self.load_level(false);
                self.test_play_hints(20, now);
                wait = 1.1;
            }
            27 => self.snap(ctx, &t, "8-expert-clair"),
            28 | 29 => {
                self.test_click(false, now);
                wait = 0.12;
            }
            30 => {
                self.test_click(false, now);
                wait = 0.75;
            }
            31 => {
                self.snap(ctx, &t, "9-plus-de-vies");
                t.log.push(format!("Plus de vies affiché : {}", b(self.card == Card::Fail)));
            }
            32 => {
                self.undo();
                wait = 0.2;
            }
            33 => {
                t.log.push(format!(
                    "Annulation depuis la carte : vies={} (attendu 1), carte fermée = {}",
                    self.lives,
                    b(self.card != Card::Fail)
                ));
                // Défi du jour (date fixe pendant le parcours) : joué jusqu'au bout.
                self.apply(Action::Daily, ctx, now);
                wait = 0.6;
            }
            34 => {
                t.log.push(format!(
                    "Défi du jour : ouvert = {}, {} flèches, forme {}, vies={} (attendu 3)",
                    b(self.daily),
                    self.level.arrows.len(),
                    self.level.shape_name,
                    self.lives
                ));
                self.snap(ctx, &t, "10-defi");
            }
            35 => {
                if self.level.remaining() > 0 {
                    self.test_click(true, now);
                    wait = 0.04;
                    advance = false;
                } else {
                    wait = 2.0;
                }
            }
            36 => {
                self.snap(ctx, &t, "11-defi-reussi");
                t.log.push(format!(
                    "Défi réussi : carte = {}, défis réussis = {} (attendu 1), série = {} (attendu 1)",
                    b(self.card == Card::Win),
                    self.s.daily.done,
                    self.streak()
                ));
            }
            37 => {
                // Étape à part : la capture précédente est prise à l'image suivante.
                self.apply(Action::NextLevel, ctx, now);
                wait = 0.5;
            }
            38 => {
                t.log.push(format!(
                    "Retour au jeu : défi fermé = {}, difficulté {} niveau {}",
                    b(!self.daily),
                    self.s.difficulty,
                    self.level_number
                ));
                self.apply(Action::OpenStats, ctx, now);
                wait = 0.3;
            }
            39 => {
                self.snap(ctx, &t, "12-statistiques");
                t.log.push(format!(
                    "Statistiques : carte = {}, parties gagnées = {}, flèches bloquées = {}",
                    b(self.card == Card::Stats),
                    self.s.stats.wins,
                    self.s.stats.mistakes
                ));
            }
            40 => {
                self.apply(Action::CloseStats, ctx, now);
                self.apply(Action::TogglePause, ctx, now);
                wait = 0.6;
            }
            41 => {
                self.snap(ctx, &t, "13-pause");
                t.log.push(format!(
                    "Pause : active = {}, chronomètre arrêté = {}, plateau bloqué = {}",
                    b(self.paused),
                    b(self.clock.since.is_none()),
                    b(!self.board.input_enabled)
                ));
            }
            42 => {
                self.apply(Action::TogglePause, ctx, now);
                t.log.push(format!(
                    "Reprise : pause = {}, chronomètre relancé = {}",
                    b(self.paused),
                    b(self.clock.since.is_some())
                ));
            }
            // Les trois thèmes ajoutés en 1.13.0, un par capture.
            43 | 45 | 47 => {
                self.apply(Action::SetTheme(2 + (t.step as usize - 43) / 2), ctx, now);
                wait = 0.3;
            }
            44 => self.snap(ctx, &t, "14-pastel"),
            46 => self.snap(ctx, &t, "15-neon"),
            48 => {
                self.snap(ctx, &t, "16-sepia");
                t.log.push(format!("Thèmes : {} proposés, dernier essayé = {}", THEME_NAMES.len(), THEME_NAMES[self.s.theme_id()].0));
                t.log.push("Parcours terminé sans exception.".to_owned());
                wait = 0.3;
            }
            _ => {
                let _ = std::fs::write(t.dir.join("autotest.txt"), t.log.join("\r\n") + "\r\n");
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
        }
        if advance {
            t.step += 1;
        }
        t.next_at = now + wait;
        self.autotest = Some(t);
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let mut actions = Vec::new();

        // Barre de titre et infobulles assorties au thème
        if self.theme_sent != Some(self.theme.dark) {
            self.theme_sent = Some(self.theme.dark);
            let dark = self.theme.dark;
            ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });
            ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(if dark {
                egui::SystemTheme::Dark
            } else {
                egui::SystemTheme::Light
            }));
        }
        self.track_window(&ctx, now);
        if self.start_fullscreen {
            // Demandé ici plutôt qu'à la création : la fenêtre garde ainsi sa taille normale en mémoire.
            self.start_fullscreen = false;
            let was_maximized = self.was_maximized;
            self.set_fullscreen(&ctx, true, now);
            self.was_maximized = was_maximized;
        }

        // Le chronomètre s'arrête quand la fenêtre perd le focus, et la partie est enregistrée.
        let focused = ctx.input(|i| i.focused);
        if focused != self.was_focused && self.autotest.is_none() {
            self.was_focused = focused;
            if !focused {
                self.clock.stop();
                self.save_progress();
            } else if self.card == Card::None {
                self.resume_clock();
            }
        }

        if let Some((at, card)) = self.pending_card {
            if now >= at {
                self.pending_card = None;
                // L'erreur a pu être annulée, ou le niveau relancé, entre-temps.
                let still_valid = match card {
                    Card::Fail => self.finished && self.lives <= 0,
                    _ => self.finished,
                };
                if still_valid {
                    self.card = card;
                    if card == Card::Win {
                        self.win_shown_at = now;
                    }
                }
            } else {
                ctx.request_repaint();
            }
        }
        if let Some(at) = self.tutorial_end_at {
            if now >= at {
                self.tutorial_end_at = None;
                if self.tutorial > 0 {
                    self.finish_tutorial();
                }
            } else {
                ctx.request_repaint();
            }
        }
        self.keys(&ctx, &mut actions);
        self.update_progress(&ctx, now);

        egui::Panel::top("barre")
            .exact_size(70.0)
            .show_separator_line(false)
            .frame(Frame::new().fill(self.theme.panel))
            .show(ui, |ui| self.top_bar(ui, &mut actions));

        let mut events = Vec::new();
        let mut board_rect = Rect::NOTHING;
        egui::CentralPanel::default().frame(Frame::new().fill(self.theme.bg)).show(ui, |ui| {
            let rect = ui.max_rect();
            board_rect = rect;
            events = self.board.ui(ui, &mut self.level, &self.theme, now);
            ui.painter().text(
                pos2(rect.center().x, rect.bottom() - 7.0),
                Align2::CENTER_BOTTOM,
                t(
                    "Clic : faire sortir la flèche   ·   Clic droit maintenu : voir sa trajectoire   ·   Molette : zoom   ·   Glisser : déplacer   ·   F11 : plein écran",
                    "Click: send the arrow out   ·   Hold right click: see its path   ·   Wheel: zoom   ·   Drag: move   ·   F11: full screen",
                ),
                regular(11.5),
                self.theme.subtext,
            );
            if self.undo_available() {
                // Annulation de la dernière erreur, une fois par niveau : petit bouton en bas à droite.
                let corner = Rect::from_min_max(rect.min, rect.max - vec2(12.0, 33.0));
                ui.scope_builder(UiBuilder::new().max_rect(corner).layout(Layout::bottom_up(Align::Max)), |ui| {
                    if pill(ui, &self.theme, Pill::Small, Some(ICON_UNDO), t("Annuler  ·  Ctrl+Z", "Undo  ·  Ctrl+Z"))
                        .on_hover_text(t("Annuler la dernière erreur, une fois par niveau (Ctrl+Z)", "Undo the last mistake, once per level (Ctrl+Z)"))
                        .clicked()
                    {
                        actions.push(Action::Undo);
                    }
                });
            }
            if self.tutorial == 0 && !self.finished {
                // Pause : petit bouton en bas à droite.
                let corner = Rect::from_min_max(rect.min, rect.max - vec2(12.0, 3.0));
                ui.scope_builder(UiBuilder::new().max_rect(corner).layout(Layout::bottom_up(Align::Max)), |ui| {
                    if pill(ui, &self.theme, Pill::Small, None, "Pause  ·  P")
                        .on_hover_text(t("Mettre la partie en pause (P)", "Pause the game (P)"))
                        .clicked()
                    {
                        actions.push(Action::TogglePause);
                    }
                });
            }
            if self.tutorial == 0 {
                // Défi du jour : petit bouton en bas à gauche, coché quand le défi du jour est réussi.
                let corner = Rect::from_min_max(rect.min + vec2(12.0, 0.0), rect.max - vec2(0.0, 3.0));
                ui.scope_builder(UiBuilder::new().max_rect(corner).layout(Layout::bottom_up(Align::Min)), |ui| {
                    let done = self.s.daily.last_day == self.today;
                    let text = if self.daily {
                        t("◀  Retour au jeu", "◀  Back to the game")
                    } else if done {
                        t("Défi du jour  ✓", "Daily challenge  ✓")
                    } else {
                        t("Défi du jour", "Daily challenge")
                    };
                    let streak = self.streak();
                    let hover = if lang::english() {
                        format!("One board a day, the same for everyone (D). Streak: {streak}")
                    } else {
                        format!("Un plateau par jour, le même pour tous (D). Série : {streak}")
                    };
                    if pill(ui, &self.theme, Pill::Small, None, text).on_hover_text(hover).clicked() {
                        actions.push(Action::Daily);
                    }
                });
            }
            if self.tutorial > 0 {
                self.tutorial_banner(ui, rect, &mut actions);
            }
            self.pause_veil(ui, rect, now, &mut actions);
        });
        for event in events {
            match event {
                BoardEvent::Removed => self.on_removed(now),
                BoardEvent::Blocked => self.on_blocked(now),
                BoardEvent::Guide => {
                    if self.tutorial == 3 {
                        self.set_tutorial_step(4);
                    }
                }
            }
        }

        match self.card {
            Card::Win => self.win_card(&ctx, &mut actions),
            Card::Fail => self.fail_card(&ctx, &mut actions),
            Card::Options => self.options_card(&ctx, &mut actions),
            Card::Levels => self.levels_card(&ctx, &mut actions),
            Card::Stats => self.stats_card(&ctx, &mut actions),
            Card::None => {}
        }
        if self.confetti.as_ref().is_some_and(|c| !c.draw(&ctx, board_rect, &self.theme, now)) {
            self.confetti = None;
        }
        for action in actions {
            self.apply(action, &ctx, now);
        }

        self.autotest_tick(&ctx, now);
        if self.clock.since.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn on_exit(&mut self) {
        if self.autotest.is_none() {
            self.save_window();
            self.save_progress();
        }
    }
}

// ---------- Petits composants ----------

#[derive(Clone, Copy)]
enum Pill {
    Normal,
    Primary,
    Segment(bool),
    Small,
}

fn pill_metrics(kind: Pill) -> (FontId, Vec2, f32, f32, f32) {
    // police, marge intérieure, rayon, taille du pictogramme, espace après le pictogramme
    match kind {
        Pill::Normal => (regular(14.0), vec2(14.0, 8.0), 9.0, 14.0, 7.0),
        Pill::Primary => (semibold(15.0), vec2(22.0, 11.0), 10.0, 15.0, 7.0),
        Pill::Segment(_) => (regular(14.0), vec2(14.0, 7.0), 8.0, 14.0, 7.0),
        Pill::Small => (regular(12.5), vec2(10.0, 4.0), 9.0, 12.5, 6.0),
    }
}

fn pill_size(ui: &egui::Ui, kind: Pill, icon: Option<&str>, text: &str) -> Vec2 {
    let (font, pad, _, icon_size, gap) = pill_metrics(kind);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER);
    let icon_w = icon.map_or(0.0, |i| {
        ui.painter().layout_no_wrap(i.to_owned(), icons(icon_size), Color32::PLACEHOLDER).size().x + gap
    });
    vec2(galley.size().x + icon_w + pad.x * 2.0, galley.size().y + pad.y * 2.0)
}

/// Bouton arrondi, avec pictogramme facultatif.
fn pill(ui: &mut egui::Ui, th: &Theme, kind: Pill, icon: Option<&str>, text: &str) -> egui::Response {
    pill_enabled(ui, th, kind, icon, text, true)
}

fn pill_enabled(
    ui: &mut egui::Ui,
    th: &Theme,
    kind: Pill,
    icon: Option<&str>,
    text: &str,
    enabled: bool,
) -> egui::Response {
    let (font, pad, radius, icon_size, gap) = pill_metrics(kind);
    let placeholder = Color32::PLACEHOLDER;
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, placeholder);
    let icon_galley = icon.map(|i| ui.painter().layout_no_wrap(i.to_owned(), icons(icon_size), placeholder));
    let icon_w = icon_galley.as_ref().map_or(0.0, |g| g.size().x + gap);
    let size = vec2(galley.size().x + icon_w + pad.x * 2.0, galley.size().y + pad.y * 2.0);
    let (rect, mut response) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    if enabled {
        response = response.on_hover_cursor(CursorIcon::PointingHand);
    }
    let hovered = enabled && response.hovered();
    let (mut fill, mut color) = match kind {
        Pill::Normal | Pill::Small => (if hovered { th.button_hover } else { th.button }, th.text),
        Pill::Primary => (if hovered { th.accent_hover } else { th.accent }, Color32::WHITE),
        Pill::Segment(true) => (th.accent, Color32::WHITE),
        Pill::Segment(false) => (if hovered { th.button_hover } else { th.button }, th.text),
    };
    if !enabled {
        // Un bouton inactif est fondu à 45 % dans la carte qui le porte.
        fill = mix(th.card, fill, 0.45);
        color = mix(th.card, color, 0.45);
    }
    let painter = ui.painter();
    painter.rect_filled(rect, radius, fill);
    let mut x = rect.left() + pad.x;
    if let Some(g) = icon_galley {
        painter.galley(pos2(x, rect.center().y - g.size().y / 2.0 + 1.0), g.clone(), color);
        x += g.size().x + gap;
    }
    painter.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, color);
    response
}

/// Titre de section d'une carte (« THÈME », « DIFFICULTÉ »…).
fn section(ui: &mut egui::Ui, th: &Theme, title: &str) {
    ui.add_space(14.0);
    label(ui, title, semibold(12.0), th.subtext);
    ui.add_space(6.0);
}

/// Rangée de boutons à choix unique. Renvoie l'indice de celui qui vient d'être cliqué.
fn segments(ui: &mut egui::Ui, th: &Theme, items: &[(&str, bool)]) -> Option<usize> {
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        for (i, (text, selected)) in items.iter().enumerate() {
            if pill(ui, th, Pill::Segment(*selected), None, text).clicked() {
                picked = Some(i);
            }
        }
    });
    ui.add_space(6.0);
    picked
}

fn difficulty_items(selected: usize) -> Vec<(&'static str, bool)> {
    game::DIFFICULTY_NAMES.iter().enumerate().map(|(i, n)| (lang::name(n), i == selected)).collect()
}

fn label(ui: &mut egui::Ui, text: &str, font: FontId, color: Color32) {
    ui.label(egui::RichText::new(text).font(font).color(color));
}

fn text_width(ui: &egui::Ui, text: &str, font: FontId) -> f32 {
    ui.painter().layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER).size().x
}

/// Courbe qui dépasse légèrement sa cible avant d'y revenir (0 → 1).
fn ease_out_back(t: f32) -> f32 {
    const C1: f32 = 1.70158;
    let u = t - 1.0;
    1.0 + (C1 + 1.0) * u * u * u + C1 * u * u
}

/// « 1 étoile », « 3 étoiles », dans la langue en cours.
fn stars_text(stars: i32) -> String {
    if stars == 1 { t("1 étoile", "1 star").to_owned() } else { format!("{stars} {}", t("étoiles", "stars")) }
}

fn format_time(seconds: f64) -> String {
    let total = seconds.max(0.0) as u64;
    let (h, m, s) = (total / 3600, total / 60 % 60, total % 60);
    if h >= 1 { format!("{h}:{m:02}:{s:02}") } else { format!("{m:02}:{s:02}") }
}
