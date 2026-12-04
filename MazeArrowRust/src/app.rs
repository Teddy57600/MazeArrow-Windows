//! Fenêtre principale : barre du haut, plateau, cartes (victoire, échec, options), sauvegarde.

use crate::board::{Board, BoardEvent};
use crate::game::{self, Level};
use crate::settings::{SavedGame, Settings};
use crate::sounds;
use crate::theme::Theme;
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontFamily, FontId, Frame, Key, Layout, Margin, Rect, Sense, UiBuilder,
    Vec2, pos2, vec2,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const TITLE: &str = concat!("MazeArrow (Rust) ", env!("CARGO_PKG_VERSION"));

const ICON_HEART: &str = "\u{EB52}";
const ICON_STAR: &str = "\u{E735}";
const ICON_HINT: &str = "\u{EA80}";
const ICON_RESTART: &str = "\u{E72C}";
const ICON_OPTIONS: &str = "\u{E713}";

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
}

enum Action {
    Hint,
    Restart,
    OpenOptions,
    CloseOptions,
    NextLevel,
    SetDark(bool),
    SetZen(bool),
    SetDifficulty(usize),
    PrevLevel,
    SkipLevel,
    SetColored(bool),
    SetSound(bool),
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
}

/// Parcours automatique de l'interface (`--autotest dossier`) : joue, ouvre les options, change
/// de thème, termine un niveau et enregistre des captures, sans toucher aux réglages.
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
    last_remove_at: f64,
    clock: Stopwatch,
    finished: bool,
    card: Card,
    pending_card: Option<(f64, Card)>,
    win_stars: i32,
    win_lines: [String; 2],
    was_focused: bool,
    theme_sent: Option<bool>,
    autotest: Option<AutoTest>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, settings: Settings, autotest: Option<AutoTest>) -> Self {
        install_fonts(&cc.egui_ctx);
        sounds::set_enabled(settings.sound);
        let mut app = Self {
            theme: Theme::new(settings.dark),
            level: game::create_level(0, 1),
            level_number: 1,
            board: Board::new(),
            lives: 3,
            errors: 0,
            combo: 0,
            last_remove_at: 0.0,
            clock: Stopwatch { base: 0.0, since: None },
            finished: false,
            card: Card::None,
            pending_card: None,
            win_stars: 0,
            win_lines: [String::new(), String::new()],
            was_focused: true,
            theme_sent: None,
            autotest,
            s: settings,
        };
        app.board.colored = app.s.colored;
        app.load_level(true);
        app
    }

    // ---------- Niveaux ----------

    fn load_level(&mut self, restore: bool) {
        let diff = self.s.difficulty;
        let number = self.s.levels[diff];
        self.level = game::create_level(diff, number);
        self.level_number = number;
        self.lives = 3;
        self.errors = 0;
        self.combo = 0;
        self.finished = false;
        let mut base = 0.0;

        if let Some(saved) = self.s.current.take() {
            if restore
                && saved.gen_version == game::GEN_VERSION
                && saved.difficulty == diff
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
                    base = saved.elapsed;
                } else {
                    self.level = game::create_level(diff, number);
                }
            }
        }

        self.board.set_level(&self.level);
        self.board.input_enabled = true;
        self.card = Card::None;
        self.pending_card = None;
        self.clock.restart(base);
    }

    fn on_removed(&mut self) {
        let now = self.clock.elapsed();
        self.combo = if now - self.last_remove_at < 1.6 { self.combo + 1 } else { 0 };
        self.last_remove_at = now;
        if self.level.remaining() == 0 {
            self.win();
        } else {
            sounds::pop(self.combo);
        }
    }

    fn on_blocked(&mut self, now: f64) {
        self.errors += 1;
        self.combo = 0;
        sounds::error();
        if self.s.zen {
            return;
        }
        self.lives -= 1;
        if self.lives > 0 {
            return;
        }
        self.finished = true;
        self.clock.stop();
        self.board.input_enabled = false;
        self.pending_card = Some((now + 0.45, Card::Fail));
    }

    fn win(&mut self) {
        self.finished = true;
        self.clock.stop();
        self.board.input_enabled = false;
        sounds::win();

        self.win_stars = if self.errors == 0 { 3 } else if self.errors <= 2 { 2 } else { 1 };
        self.s.total_stars += self.win_stars;
        let diff = self.s.difficulty;
        let number = self.s.levels[diff];
        self.s.levels[diff] = number + 1;
        self.s.current = None;
        self.s.save();

        let err = match self.errors {
            0 => "sans aucune erreur".to_owned(),
            1 => "1 erreur".to_owned(),
            n => format!("{n} erreurs"),
        };
        self.win_lines = [
            format!("Niveau {number} en {}, {err}", format_time(self.clock.elapsed())),
            format!("{} étoiles au total", self.s.total_stars),
        ];
    }

    fn save_progress(&mut self) {
        if !self.finished {
            let removed: Vec<usize> = self.level.arrows.iter().filter(|a| a.removed).map(|a| a.id).collect();
            self.s.current = (!removed.is_empty()).then(|| SavedGame {
                gen_version: game::GEN_VERSION,
                difficulty: self.s.difficulty,
                level: self.s.levels[self.s.difficulty],
                removed,
                errors: self.errors,
                lives: self.lives,
                elapsed: self.clock.elapsed(),
            });
        }
        self.s.save();
    }

    // ---------- Actions ----------

    fn apply(&mut self, action: Action, now: f64) {
        match action {
            Action::Hint => {
                if !self.finished {
                    self.board.show_hint(&self.level, now);
                }
            }
            Action::Restart | Action::NextLevel => self.load_level(false),
            Action::OpenOptions => {
                if !self.finished {
                    self.card = Card::Options;
                    self.clock.stop();
                }
            }
            Action::CloseOptions => {
                self.card = Card::None;
                self.s.save();
                if !self.finished {
                    self.clock.start();
                }
            }
            Action::SetDark(dark) => {
                if dark != self.s.dark {
                    self.s.dark = dark;
                    self.theme = Theme::new(dark);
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
            Action::SetDifficulty(diff) => {
                if diff != self.s.difficulty {
                    self.s.difficulty = diff;
                    self.reload_from_options();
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
        }
    }

    fn reload_from_options(&mut self) {
        self.load_level(false);
        self.card = Card::Options;
        self.clock.stop();
    }

    fn keys(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let options = self.card == Card::Options;
        let win = self.card == Card::Win;
        let fail = self.card == Card::Fail;
        ctx.input(|i| {
            if (i.key_pressed(Key::Enter) || i.key_pressed(Key::Space)) && (win || fail) {
                actions.push(Action::NextLevel);
            }
            if i.key_pressed(Key::H) && !options && !self.finished {
                actions.push(Action::Hint);
            }
            if i.key_pressed(Key::R) && !options && !win {
                actions.push(Action::Restart);
            }
            if i.key_pressed(Key::O) && !options && !self.finished {
                actions.push(Action::OpenOptions);
            }
        });
        if !options && ctx.input(|i| i.key_pressed(Key::Num0) || i.key_pressed(Key::Home)) {
            self.board.reset_view();
        }
    }

    // ---------- Affichage ----------

    fn top_bar(&self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let th = &self.theme;
        let rect = ui.max_rect();
        let painter = ui.painter().clone();
        painter.rect_filled(Rect::from_min_max(pos2(rect.left(), rect.bottom() - 1.0), rect.max), 0.0, th.line);
        let content = Rect::from_min_max(rect.min + vec2(22.0, 12.0), rect.max - vec2(22.0, 13.0));
        let layout = |text: &str, font: FontId, color: Color32| painter.layout_no_wrap(text.to_owned(), font, color);

        // À gauche : niveau et sous-titre
        let title = layout(&format!("Niveau {}", self.level_number), semibold(21.0), th.text);
        let sub_text = if self.s.difficulty == 0 {
            format!("{}  ·  {}  ·  difficulté progressive", self.level.difficulty_name, self.level.shape_name)
        } else {
            format!("{}  ·  {}", self.level.difficulty_name, self.level.shape_name)
        };
        let sub = layout(&sub_text, regular(12.5), th.subtext);
        let top = content.center().y - (title.size().y + sub.size().y) / 2.0;
        let title_h = title.size().y;
        painter.galley(pos2(content.left(), top), title, th.text);
        painter.galley(pos2(content.left(), top + title_h), sub, th.subtext);

        // Au centre : vies, flèches restantes, temps
        let remaining = layout(&self.level.remaining().to_string(), semibold(18.0), th.text);
        let remaining_label = layout("flèches", regular(11.0), th.subtext);
        let time = layout(&format_time(self.clock.elapsed()), semibold(18.0), th.text);
        let time_label = layout("temps", regular(11.0), th.subtext);
        let zen = layout("Mode zen", regular(14.0), th.subtext);
        let heart_w = layout(ICON_HEART, icons(20.0), th.error).size().x + 4.0;
        let first_w = if self.s.zen { zen.size().x } else { heart_w * 3.0 };
        let rem_w = remaining.size().x.max(remaining_label.size().x);
        let time_w = time.size().x.max(time_label.size().x);
        let mut x = content.center().x - (first_w + 26.0 + rem_w + 26.0 + time_w) / 2.0;
        let cy = content.center().y;

        if self.s.zen {
            painter.galley(pos2(x, cy - zen.size().y / 2.0), zen, th.subtext);
        } else {
            for i in 0..3 {
                let color = if self.lives > i { th.error } else { th.button_hover };
                painter.text(pos2(x + heart_w * (i as f32 + 0.5), cy), Align2::CENTER_CENTER, ICON_HEART, icons(20.0), color);
            }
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
            if pill(ui, th, Pill::Normal, Some(ICON_RESTART), "Recommencer")
                .on_hover_text("Recommencer le niveau (R)")
                .clicked()
            {
                actions.push(Action::Restart);
            }
            if pill(ui, th, Pill::Normal, Some(ICON_HINT), "Indice")
                .on_hover_text("Montrer une flèche qui peut sortir (H)")
                .clicked()
            {
                actions.push(Action::Hint);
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
            let width = [
                text_width(ui, "Niveau terminé", semibold(26.0)),
                text_width(ui, &self.win_lines[0], regular(14.5)),
                text_width(ui, &self.win_lines[1], regular(14.5)),
                178.0,
            ]
            .into_iter()
            .fold(0.0, f32::max);
            ui.set_width(width.ceil());
            ui.vertical_centered(|ui| {
                label(ui, "Niveau terminé", semibold(26.0), th.text);
                ui.add_space(12.0);
                let (rect, _) = ui.allocate_exact_size(vec2(178.0, 56.0), Sense::hover());
                let star = |x: f32, size: f32, on: bool| {
                    ui.painter().text(
                        pos2(rect.left() + x, rect.top()),
                        Align2::CENTER_TOP,
                        ICON_STAR,
                        icons(size),
                        if on { th.star } else { th.button_hover },
                    );
                };
                star(28.0, 46.0, true);
                star(89.0, 56.0, self.win_stars >= 2);
                star(150.0, 46.0, self.win_stars >= 3);
                ui.add_space(12.0);
                label(ui, &self.win_lines[0], regular(14.5), th.subtext);
                label(ui, &self.win_lines[1], regular(14.5), th.subtext);
                ui.add_space(22.0);
                if pill(ui, th, Pill::Primary, None, "Niveau suivant").clicked() {
                    actions.push(Action::NextLevel);
                }
            });
        });
    }

    fn fail_card(&self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let th = &self.theme;
        let message = "Trois flèches étaient bloquées. On retente ?";
        self.modal(Margin::symmetric(44, 30)).show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.set_width(text_width(ui, message, regular(14.5)).ceil());
            ui.vertical_centered(|ui| {
                label(ui, "Plus de vies", semibold(26.0), th.text);
                ui.add_space(10.0);
                label(ui, message, regular(14.5), th.subtext);
                ui.add_space(22.0);
                if pill(ui, th, Pill::Primary, None, "Réessayer").clicked() {
                    actions.push(Action::NextLevel);
                }
            });
        });
    }

    fn options_card(&self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let th = &self.theme;
        let s = &self.s;
        let response = self.modal(Margin::symmetric(34, 26)).show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.set_width(452.0);
            label(ui, "Options", semibold(24.0), th.text);

            let section = |ui: &mut egui::Ui, title: &str| {
                ui.add_space(14.0);
                label(ui, title, semibold(12.0), th.subtext);
                ui.add_space(6.0);
            };
            let row = |ui: &mut egui::Ui, items: &[(&str, bool)]| -> Option<usize> {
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
            };

            section(ui, "THÈME");
            if let Some(i) = row(ui, &[("Clair", !s.dark), ("Sombre", s.dark)]) {
                actions.push(Action::SetDark(i == 1));
            }
            section(ui, "FLÈCHE BLOQUÉE");
            if let Some(i) = row(ui, &[("3 vies par niveau", !s.zen), ("Zen, sans vies", s.zen)]) {
                actions.push(Action::SetZen(i == 1));
            }
            section(ui, "DIFFICULTÉ");
            let names = game::DIFFICULTY_NAMES;
            let items: Vec<(&str, bool)> = names.iter().enumerate().map(|(i, n)| (*n, i == s.difficulty)).collect();
            if let Some(i) = row(ui, &items) {
                actions.push(Action::SetDifficulty(i));
            }
            section(ui, "NIVEAU");
            ui.horizontal(|ui| {
                if pill(ui, th, Pill::Normal, None, "◀  Précédent").clicked() {
                    actions.push(Action::PrevLevel);
                }
                ui.add_space(16.0);
                label(ui, &format!("Niveau {}", s.levels[s.difficulty]), semibold(15.0), th.text);
                ui.add_space(16.0);
                if pill(ui, th, Pill::Normal, None, "Suivant  ▶").clicked() {
                    actions.push(Action::SkipLevel);
                }
            });
            section(ui, "AFFICHAGE ET SON");
            if let Some(i) = row(ui, &[("Flèches colorées", s.colored), ("Une seule couleur", !s.colored)]) {
                actions.push(Action::SetColored(i == 0));
            }
            if let Some(i) = row(ui, &[("Sons activés", s.sound), ("Sons coupés", !s.sound)]) {
                actions.push(Action::SetSound(i == 0));
            }
            ui.add_space(14.0);
            let footer = ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if pill(ui, th, Pill::Primary, None, "Fermer").clicked() {
                    actions.push(Action::CloseOptions);
                }
            });
            let row = footer.response.rect;
            ui.painter().text(
                pos2(ui.max_rect().left(), row.center().y),
                Align2::LEFT_CENTER,
                format!("MazeArrow (Rust) — version {VERSION}"),
                regular(12.5),
                th.subtext,
            );
        });
        if response.should_close() {
            actions.push(Action::CloseOptions);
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

    fn first(&self, free: bool) -> Option<usize> {
        (0..self.level.arrows.len()).find(|&i| !self.level.arrows[i].removed && self.level.is_free(i) == free)
    }

    fn test_click(&mut self, free: bool, now: f64) {
        if let Some(id) = self.first(free) {
            match self.board.click(&mut self.level, id, now) {
                Some(BoardEvent::Removed) => self.on_removed(),
                Some(BoardEvent::Blocked) => self.on_blocked(now),
                None => {}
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
        let mut wait = 0.15;
        let mut advance = true;
        match t.step {
            0 => self.snap(ctx, &t, "1-debut"),
            1 => {
                self.test_click(false, now);
                wait = 0.13;
            }
            2 => {
                self.snap(ctx, &t, "2-fleche-bloquee");
                t.log.push(format!("Flèche bloquée : vies={} (attendu 2), erreurs={} (attendu 1)", self.lives, self.errors));
                wait = 0.6;
            }
            3 => {
                t.log.push(format!("Indice trouvé : {}", self.board.show_hint(&self.level, now)));
                wait = 0.25;
            }
            4 => self.snap(ctx, &t, "3-indice"),
            5 => {
                self.apply(Action::OpenOptions, now);
                self.apply(Action::SetDark(true), now);
                wait = 0.3;
            }
            6 => self.snap(ctx, &t, "4-options-sombre"),
            7 => {
                self.apply(Action::CloseOptions, now);
                let before = self.level.remaining();
                self.test_click(true, now);
                t.log.push(format!("Flèche libre : restantes {before} -> {}", self.level.remaining()));
                wait = 0.14;
            }
            8 => self.snap(ctx, &t, "5-sortie-sombre"),
            9 => {
                if self.level.remaining() > 0 {
                    self.test_click(true, now);
                    wait = 0.04;
                    advance = false;
                } else {
                    wait = 1.1;
                }
            }
            10 => {
                self.snap(ctx, &t, "6-victoire");
                t.log.push(format!(
                    "Victoire affichée : {}, niveau suivant = {}",
                    self.card == Card::Win,
                    self.s.levels[0]
                ));
            }
            11 => {
                self.s.levels[0] = 3;
                self.load_level(false);
                wait = 0.4;
            }
            12 => self.snap(ctx, &t, "7-silhouette-sombre"),
            13 => {
                self.apply(Action::SetDark(false), now);
                self.s.difficulty = 4;
                self.s.levels[4] = 6;
                self.load_level(false);
                wait = 0.4;
            }
            14 => self.snap(ctx, &t, "8-expert-clair"),
            15 | 16 => {
                self.test_click(false, now);
                wait = 0.12;
            }
            17 => {
                self.test_click(false, now);
                wait = 0.75;
            }
            18 => {
                self.snap(ctx, &t, "9-plus-de-vies");
                t.log.push(format!("Plus de vies affiché : {}", self.card == Card::Fail));
                t.log.push("Parcours terminé sans erreur.".to_owned());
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

        // Le chronomètre s'arrête quand la fenêtre perd le focus, et la partie est enregistrée.
        let focused = ctx.input(|i| i.focused);
        if focused != self.was_focused && self.autotest.is_none() {
            self.was_focused = focused;
            if !focused {
                self.clock.stop();
                self.save_progress();
            } else if !self.finished && self.card == Card::None {
                self.clock.start();
            }
        }

        if let Some((at, card)) = self.pending_card {
            if now >= at {
                self.pending_card = None;
                self.card = card;
            } else {
                ctx.request_repaint();
            }
        }
        self.keys(&ctx, &mut actions);

        egui::Panel::top("barre")
            .exact_size(70.0)
            .show_separator_line(false)
            .frame(Frame::new().fill(self.theme.panel))
            .show(ui, |ui| self.top_bar(ui, &mut actions));

        let mut events = Vec::new();
        egui::CentralPanel::default().frame(Frame::new().fill(self.theme.bg)).show(ui, |ui| {
            let rect = ui.max_rect();
            events = self.board.ui(ui, &mut self.level, &self.theme, now);
            ui.painter().text(
                pos2(rect.center().x, rect.bottom() - 7.0),
                Align2::CENTER_BOTTOM,
                "Clic : faire sortir la flèche   ·   Clic droit maintenu : voir sa trajectoire   ·   Molette : zoom   ·   Glisser : déplacer",
                regular(11.5),
                self.theme.subtext,
            );
        });
        for event in events {
            match event {
                BoardEvent::Removed => self.on_removed(),
                BoardEvent::Blocked => self.on_blocked(now),
            }
        }
        if self.finished && self.level.remaining() == 0 && self.card == Card::None && self.pending_card.is_none() {
            self.pending_card = Some((now + 0.52, Card::Win));
        }

        match self.card {
            Card::Win => self.win_card(&ctx, &mut actions),
            Card::Fail => self.fail_card(&ctx, &mut actions),
            Card::Options => self.options_card(&ctx, &mut actions),
            Card::None => {}
        }
        for action in actions {
            self.apply(action, now);
        }

        self.autotest_tick(&ctx, now);
        if self.clock.since.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn on_exit(&mut self) {
        if self.autotest.is_none() {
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
}

/// Bouton arrondi, avec pictogramme facultatif, aux mêmes proportions que ceux de la version .NET.
fn pill(ui: &mut egui::Ui, th: &Theme, kind: Pill, icon: Option<&str>, text: &str) -> egui::Response {
    let (font, pad, radius) = match kind {
        Pill::Normal => (regular(14.0), vec2(14.0, 8.0), 9.0),
        Pill::Primary => (semibold(15.0), vec2(22.0, 11.0), 10.0),
        Pill::Segment(_) => (regular(14.0), vec2(14.0, 7.0), 8.0),
    };
    let placeholder = Color32::PLACEHOLDER;
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, placeholder);
    let icon_galley = icon.map(|i| ui.painter().layout_no_wrap(i.to_owned(), icons(14.0), placeholder));
    let icon_w = icon_galley.as_ref().map_or(0.0, |g| g.size().x + 7.0);
    let size = vec2(galley.size().x + icon_w + pad.x * 2.0, galley.size().y + pad.y * 2.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let hovered = response.hovered();
    let (fill, color) = match kind {
        Pill::Normal => (if hovered { th.button_hover } else { th.button }, th.text),
        Pill::Primary => (if hovered { th.accent_hover } else { th.accent }, Color32::WHITE),
        Pill::Segment(true) => (th.accent, Color32::WHITE),
        Pill::Segment(false) => (if hovered { th.button_hover } else { th.button }, th.text),
    };
    let painter = ui.painter();
    painter.rect_filled(rect, radius, fill);
    let mut x = rect.left() + pad.x;
    if let Some(g) = icon_galley {
        painter.galley(pos2(x, rect.center().y - g.size().y / 2.0 + 1.0), g.clone(), color);
        x += g.size().x + 7.0;
    }
    painter.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, color);
    response
}

fn label(ui: &mut egui::Ui, text: &str, font: FontId, color: Color32) {
    ui.label(egui::RichText::new(text).font(font).color(color));
}

fn text_width(ui: &egui::Ui, text: &str, font: FontId) -> f32 {
    ui.painter().layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER).size().x
}

fn format_time(seconds: f64) -> String {
    let total = seconds.max(0.0) as u64;
    let (h, m, s) = (total / 3600, total / 60 % 60, total % 60);
    if h >= 1 { format!("{h}:{m:02}:{s:02}") } else { format!("{m:02}:{s:02}") }
}
