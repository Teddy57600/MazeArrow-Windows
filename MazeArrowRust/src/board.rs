//! Plateau de jeu : dessin des flèches, animations, zoom, déplacement et clics.

use crate::game::{Arrow, Level};
use crate::theme::{Theme, mix};
use eframe::egui::epaint::PathShape;
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontFamily, FontId, PointerButton, Pos2, Rect, Sense, Stroke, Vec2, pos2, vec2,
};
use std::f64::consts::PI;

const PAD: f32 = 30.0;
const LINE_WIDTH: f32 = 0.24; // en fraction de case
const CORNER_RADIUS: f32 = 0.34;
const VIEW_MARGIN: f32 = 24.0; // un peu moins que PAD : un plateau non déplacé est toujours « visible »
const PAN_DURATION: f64 = 0.35;
const MAX_ZOOM: f32 = 6.0;
// Ouverture d'un niveau : les flèches se tracent de la queue à la tête, en vague depuis le centre.
// Le tout dure moins d'une demi-seconde, et un clic l'interrompt.
const INTRO_SPREAD: f64 = 0.22;
const INTRO_DRAW: f64 = 0.18;
const TRAIL_LENGTH: f64 = 2.5; // sillage d'une flèche qui sort, en cases
const FREED_DELAY: f64 = 0.1;
const FREED_PULSE: f64 = 0.5;
const JOLT: f64 = 0.2;
const COMBO_TEXT: f64 = 0.8;
const WAVE: f64 = 0.55; // onde des points à la fin du niveau
// Puis le plateau vidé fait un tour sur lui-même, en reculant un peu pour que ses coins restent en vue.
const SPIN_DELAY: f64 = 0.2;
const SPIN: f64 = 1.0;

#[derive(Clone)]
struct Vis {
    offset: f64,
    opacity: f32,
    animating: bool,
    flash_until: f64,
    /// Retard de tracé à l'ouverture du niveau.
    delay: f64,
    /// Instant où la flèche est devenue libre (0 = pas de pulsation à montrer).
    freed_at: f64,
    /// Sursaut de l'obstacle qu'une flèche vient de heurter : instant et direction du choc.
    jolt_at: f64,
    jolt_dir: Vec2,
}

struct Anim {
    id: usize,
    exit: bool,
    start: f64,
    dur: f64,
    dist: f64,
}

pub enum BoardEvent {
    Removed,
    Blocked,
    /// Le joueur a demandé la trajectoire d'une flèche (clic droit).
    Guide,
}

pub struct Board {
    vis: Vec<Vis>,
    anims: Vec<Anim>,
    zoom: f32,
    /// Limite basse du zoom arrière (1 = pas de réduction).
    min_zoom: f32,
    /// Réduction choisie par le joueur, reprise à chaque nouveau niveau (au plus 1).
    rest_zoom: f32,
    pan: Vec2,
    scale: f32,
    origin: Pos2,
    /// Zone du plateau à l'écran, lors de la dernière image.
    view: Rect,
    /// Recentrage animé sur la flèche de l'indice : départ, arrivée, instant de départ.
    pan_anim: Option<(Vec2, Vec2, f64)>,
    hover: Option<usize>,
    hint: Option<usize>,
    hint_until: f64,
    guide: Option<usize>,
    /// Flèche désignée par le tutoriel : elle pulse tant qu'elle est désignée.
    pub coach: Option<usize>,
    /// Espace réservé en haut du plateau (bandeau du tutoriel).
    pub top_inset: f32,
    pub input_enabled: bool,
    /// Faux pendant le parcours automatique : le curseur de la souris ne doit pas marquer les captures.
    pub hover_enabled: bool,
    pub colored: bool,
    /// Animations complètes (faux = « animations réduites » des options).
    pub effects: bool,
    /// Les flèches libres « respirent » : aide visuelle, en option.
    pub breathe: bool,
    /// Halo bref sur les flèches qu'une sortie vient de libérer : aide visuelle, réglable.
    pub freed_halo: bool,
    /// Flèches qui peuvent sortir, tenu à jour à chaque changement du niveau.
    free: Vec<bool>,
    intro_pending: bool,
    intro: Option<f64>,
    /// Compteur d'enchaînement affiché près de la dernière sortie : case, valeur, instant.
    combo: Option<(f64, f64, i32, f64)>,
    last_exit: (f64, f64),
    /// Fin du niveau : instant, case d'où part l'onde des points, distance la plus grande.
    finale: Option<(f64, f64, f64, f64)>,
    /// Contour de la forme du niveau, en segments (coordonnées en cases).
    outline: Vec<[(f64, f64); 2]>,
    /// Tour de victoire en cours : centre du plateau à l'écran, sinus et cosinus de l'angle, échelle.
    spin: Option<(Pos2, f32, f32, f32)>,
}

impl Board {
    pub fn new() -> Self {
        Self {
            vis: Vec::new(),
            anims: Vec::new(),
            zoom: 1.0,
            min_zoom: 0.4,
            rest_zoom: 1.0,
            pan: Vec2::ZERO,
            scale: 1.0,
            origin: Pos2::ZERO,
            view: Rect::NOTHING,
            pan_anim: None,
            hover: None,
            hint: None,
            hint_until: 0.0,
            guide: None,
            coach: None,
            top_inset: 0.0,
            input_enabled: true,
            hover_enabled: true,
            colored: true,
            effects: true,
            breathe: false,
            freed_halo: true,
            free: Vec::new(),
            intro_pending: false,
            intro: None,
            combo: None,
            last_exit: (0.0, 0.0),
            finale: None,
            outline: Vec::new(),
            spin: None,
        }
    }

    pub fn set_level(&mut self, level: &Level) {
        let (cx, cy) = (level.width as f64 / 2.0, level.height as f64 / 2.0);
        let far = (cx * cx + cy * cy).sqrt().max(1.0);
        self.vis = level
            .arrows
            .iter()
            .map(|a| {
                let (dx, dy) = (a.cells[0].x as f64 + 0.5 - cx, a.cells[0].y as f64 + 0.5 - cy);
                Vis {
                    offset: 0.0,
                    opacity: 1.0,
                    animating: false,
                    flash_until: 0.0,
                    delay: INTRO_SPREAD * (dx * dx + dy * dy).sqrt() / far,
                    freed_at: 0.0,
                    jolt_at: 0.0,
                    jolt_dir: Vec2::ZERO,
                }
            })
            .collect();
        self.free = (0..level.arrows.len()).map(|i| level.is_free(i)).collect();
        self.intro_pending = self.effects;
        self.intro = None;
        self.combo = None;
        self.finale = None;
        self.spin = None;
        self.outline.clear();
        for y in 0..level.height {
            for x in 0..level.width {
                if !level.mask_at(x, y) {
                    continue;
                }
                let (fx, fy) = (x as f64, y as f64);
                let outside = |nx: i32, ny: i32| !level.in_bounds(nx, ny) || !level.mask_at(nx, ny);
                if outside(x, y - 1) {
                    self.outline.push([(fx, fy), (fx + 1.0, fy)]);
                }
                if outside(x, y + 1) {
                    self.outline.push([(fx, fy + 1.0), (fx + 1.0, fy + 1.0)]);
                }
                if outside(x - 1, y) {
                    self.outline.push([(fx, fy), (fx, fy + 1.0)]);
                }
                if outside(x + 1, y) {
                    self.outline.push([(fx + 1.0, fy), (fx + 1.0, fy + 1.0)]);
                }
            }
        }
        self.anims.clear();
        self.hover = None;
        self.hint = None;
        self.guide = None;
        self.coach = None;
        // Un nouveau niveau reprend la réduction choisie par le joueur, jamais un agrandissement.
        self.reset_view();
        self.zoom = self.rest_zoom.clamp(self.min_zoom, 1.0);
    }

    /// Taille normale : le plateau remplit la fenêtre.
    pub fn reset_view(&mut self) {
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
        self.pan_anim = None;
    }

    /// Taille d'affichage : 1 = le plateau remplit la fenêtre, moins = réduit, plus = agrandi.
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Réduction à reprendre à chaque nouveau niveau ; elle s'applique aussi tout de suite.
    pub fn set_rest_zoom(&mut self, zoom: f32) {
        self.rest_zoom = zoom.clamp(self.min_zoom, 1.0);
        self.zoom = self.rest_zoom;
    }

    /// Limite basse du zoom arrière (1 = pas de réduction) ; la vue en cours s'y conforme.
    pub fn set_min_zoom(&mut self, min: f32) {
        self.min_zoom = min.clamp(0.1, 1.0);
        self.rest_zoom = self.rest_zoom.max(self.min_zoom);
        self.zoom = self.zoom.max(self.min_zoom);
    }

    /// Centre de la zone du plateau à l'écran.
    pub fn view_center(&self) -> Pos2 {
        self.view.center()
    }

    /// Molette tournée de `notches` crans (positif = agrandir), le curseur étant en `p`.
    pub fn wheel(&mut self, level: &Level, notches: f32, p: Pos2) {
        let rect = self.view;
        self.pan_anim = None;
        let wx = ((p.x - self.origin.x) / self.scale) as f64;
        let wy = ((p.y - self.origin.y) / self.scale) as f64;
        let old = self.zoom;
        let mut zoom = (old * 1.18f32.powf(notches)).clamp(self.min_zoom, MAX_ZOOM);
        // La taille normale est un cran franc : on s'y arrête en passant du réduit à l'agrandi.
        if (old - 1.0) * (zoom - 1.0) < 0.0 || (zoom - 1.0).abs() < 0.001 {
            zoom = 1.0;
        }
        self.zoom = zoom;
        if zoom > 1.0 {
            // Agrandi : le point sous le curseur ne bouge pas.
            self.layout(rect, level);
            self.pan += p - self.to_screen(wx, wy);
        } else if zoom == 1.0 {
            self.pan = Vec2::ZERO;
        }
        // Réduit : le plateau garde sa place, centré sauf si le joueur l'a déplacé.
        self.layout(rect, level);
    }

    /// Met en évidence la flèche la plus utile à sortir (celle qui en libère le plus) et ramène la
    /// vue sur elle si elle n'est pas entièrement visible. Renvoie false si aucune ne peut sortir.
    pub fn show_hint(&mut self, level: &Level, now: f64) -> bool {
        let Some((best, _, _)) = level.best_hint() else { return false };
        self.hint = Some(best);
        self.hint_until = now + 2.4;
        self.bring_into_view(&level.arrows[best], now);
        true
    }

    /// Coins, à l'écran, du rectangle qui contient la flèche.
    fn arrow_corners(&self, a: &Arrow) -> (Pos2, Pos2) {
        let x0 = a.cells.iter().map(|c| c.x).min().unwrap_or(0);
        let x1 = a.cells.iter().map(|c| c.x).max().unwrap_or(0) + 1;
        let y0 = a.cells.iter().map(|c| c.y).min().unwrap_or(0);
        let y1 = a.cells.iter().map(|c| c.y).max().unwrap_or(0) + 1;
        (self.to_screen(x0 as f64, y0 as f64), self.to_screen(x1 as f64, y1 as f64))
    }

    /// La flèche tient-elle entièrement dans la vue ?
    fn is_in_view(&self, a: &Arrow) -> bool {
        let (p0, p1) = self.arrow_corners(a);
        let v = self.view;
        p0.x >= v.left() + VIEW_MARGIN
            && p1.x <= v.right() - VIEW_MARGIN
            && p0.y >= v.top() + self.top_inset + VIEW_MARGIN
            && p1.y <= v.bottom() - VIEW_MARGIN
    }

    /// Pour le parcours automatique : la flèche de l'indice est-elle entièrement visible ?
    pub fn hint_in_view(&self, level: &Level) -> bool {
        self.hint.is_some_and(|h| self.is_in_view(&level.arrows[h]))
    }

    /// Pour le parcours automatique : impose un zoom et un décalage de la vue.
    pub fn set_view(&mut self, zoom: f32, pan: Vec2) {
        self.zoom = zoom.clamp(self.min_zoom, MAX_ZOOM);
        self.pan = pan;
        self.pan_anim = None;
    }

    /// Déplace la vue, en douceur, pour que la flèche soit entièrement visible.
    fn bring_into_view(&mut self, a: &Arrow, now: f64) {
        let v = self.view;
        if !v.is_positive() || self.is_in_view(a) {
            return;
        }
        let mut target = Vec2::ZERO; // sans zoom, le plateau entier tient dans la vue : on le remet en place
        if self.zoom > 1.0 {
            // Une flèche plus grande que la vue est centrée sur sa tête plutôt que sur son milieu.
            let (p0, p1) = self.arrow_corners(a);
            let fits = p1.x - p0.x <= v.width() - 2.0 * VIEW_MARGIN
                && p1.y - p0.y <= v.height() - self.top_inset - 2.0 * VIEW_MARGIN;
            let focus = if fits {
                pos2((p0.x + p1.x) / 2.0, (p0.y + p1.y) / 2.0)
            } else {
                self.to_screen(a.head().x as f64 + 0.5, a.head().y as f64 + 0.5)
            };
            let center = v.center() + vec2(0.0, self.top_inset / 2.0);
            target = self.pan + (center - focus);
        }
        self.pan_anim = Some((self.pan, target, now));
    }

    /// Affiche « ×n » près de la dernière flèche sortie (enchaînement de sorties rapides).
    pub fn show_combo(&mut self, n: i32, now: f64) {
        if self.effects {
            self.combo = Some((self.last_exit.0, self.last_exit.1, n, now));
        }
    }

    /// Même effet qu'un clic de souris sur la flèche.
    pub fn click(&mut self, level: &mut Level, id: usize, now: f64) -> Option<BoardEvent> {
        if level.arrows[id].removed {
            return None;
        }
        self.anims.retain(|a| a.id != id);
        self.vis[id].offset = 0.0;
        let (blocker, free) = level.first_blocker(id);
        self.vis[id].animating = true;
        match blocker {
            None => {
                let len = level.arrows[id].cells.len();
                level.remove(id);
                if self.hover == Some(id) {
                    self.hover = None;
                }
                if self.guide == Some(id) {
                    self.guide = None;
                }
                let dist = free as f64 + len as f64 + 1.5;
                let mut dur = (0.22 + 0.03 * dist).min(0.95);
                let head = level.arrows[id].head();
                self.last_exit = (head.x as f64 + 0.5, head.y as f64 + 0.5);
                // Les flèches que cette sortie vient de libérer le signalent par une pulsation.
                for j in 0..level.arrows.len() {
                    let free_now = level.is_free(j);
                    if self.effects && self.freed_halo && free_now && !self.free[j] {
                        self.vis[j].freed_at = now + FREED_DELAY;
                    }
                    self.free[j] = free_now;
                }
                if self.effects && level.remaining() == 0 {
                    // Dernière flèche : elle part plus lentement, et une onde parcourt les points.
                    dur *= 1.6;
                    let far = [(0, 0), (level.width, 0), (0, level.height), (level.width, level.height)]
                        .iter()
                        .map(|&(x, y)| {
                            let (dx, dy) = (x as f64 - self.last_exit.0, y as f64 - self.last_exit.1);
                            (dx * dx + dy * dy).sqrt()
                        })
                        .fold(1.0, f64::max);
                    self.finale = Some((now, self.last_exit.0, self.last_exit.1, far));
                }
                self.anims.push(Anim { id, exit: true, start: now, dist, dur });
                Some(BoardEvent::Removed)
            }
            Some(b) => {
                let dur = 0.28 + 0.02 * free as f64;
                self.anims.push(Anim { id, exit: false, start: now, dist: free as f64 + 0.4, dur });
                self.vis[b].flash_until = now + 0.55;
                if self.effects {
                    // L'obstacle sursaute au moment du choc, dans le sens de la flèche qui le heurte.
                    self.vis[b].jolt_at = now + dur / 2.0;
                    self.vis[b].jolt_dir = vec2(level.arrows[id].dx as f32, level.arrows[id].dy as f32);
                }
                Some(BoardEvent::Blocked)
            }
        }
    }

    fn layout(&mut self, rect: Rect, level: &Level) {
        let aw = (rect.width() - 2.0 * PAD).max(50.0);
        let ah = (rect.height() - 2.0 * PAD - self.top_inset).max(50.0);
        let (w, h) = (level.width as f32, level.height as f32);
        self.scale = (aw / w).min(ah / h) * self.zoom;
        let center = rect.center() + vec2(0.0, self.top_inset / 2.0);
        self.origin = center - vec2(w * self.scale / 2.0, h * self.scale / 2.0) + self.pan;
    }

    fn to_screen(&self, cx: f64, cy: f64) -> Pos2 {
        let p = pos2(self.origin.x + cx as f32 * self.scale, self.origin.y + cy as f32 * self.scale);
        match self.spin {
            Some((center, sin, cos, k)) => {
                let v = p - center;
                center + vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos) * k
            }
            None => p,
        }
    }

    /// Direction d'une flèche à l'écran : tournée avec le plateau pendant le tour de victoire.
    fn turned(&self, v: Vec2) -> Vec2 {
        match self.spin {
            Some((_, sin, cos, _)) => vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos),
            None => v,
        }
    }

    fn arrow_at_screen(&self, level: &Level, p: Pos2) -> Option<usize> {
        let x = ((p.x - self.origin.x) / self.scale).floor() as i32;
        let y = ((p.y - self.origin.y) / self.scale).floor() as i32;
        level.arrow_at(x, y)
    }

    /// Dessine le plateau dans tout l'espace disponible et traite la souris.
    pub fn ui(&mut self, ui: &mut egui::Ui, level: &mut Level, theme: &Theme, now: f64) -> Vec<BoardEvent> {
        let mut events = Vec::new();
        let rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(rect, Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        self.view = rect;
        if let Some((from, to, start)) = self.pan_anim {
            let t = ((now - start) / PAN_DURATION) as f32;
            if t >= 1.0 {
                self.pan = to;
                self.pan_anim = None;
            } else {
                self.pan = from + (to - from) * (1.0 - (1.0 - t).powi(3));
                ui.ctx().request_repaint();
            }
        }
        self.layout(rect, level);

        // --- Souris ---
        let pointer = response.hover_pos();
        if let Some(p) = pointer {
            let notches: f32 = ui.input(|i| {
                i.events
                    .iter()
                    .map(|e| match e {
                        egui::Event::MouseWheel { unit, delta, .. } => match unit {
                            egui::MouseWheelUnit::Line => delta.y,
                            egui::MouseWheelUnit::Point => delta.y / 50.0,
                            egui::MouseWheelUnit::Page => delta.y * 3.0,
                        },
                        _ => 0.0,
                    })
                    .sum()
            });
            if notches != 0.0 {
                self.wheel(level, notches, p);
            }
        }
        if self.intro_pending {
            self.intro_pending = false;
            self.intro = Some(now);
        }
        if self.intro.is_some_and(|start| now - start > INTRO_SPREAD + INTRO_DRAW) {
            self.intro = None;
        }
        if ui.input(|i| i.pointer.primary_pressed()) && response.contains_pointer() {
            self.pan_anim = None; // le joueur reprend la main sur la vue
            self.intro = None; // et le tracé d'ouverture se termine aussitôt
        }
        if response.dragged_by(PointerButton::Primary) {
            self.pan_anim = None;
            self.pan += response.drag_delta();
            self.layout(rect, level);
        }

        let dragging = response.dragged();
        self.hover = match pointer {
            Some(p) if self.input_enabled && self.hover_enabled && !dragging => self.arrow_at_screen(level, p),
            _ => None,
        };
        if self.hover.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        let (right_pressed, right_down) = ui.input(|i| (i.pointer.secondary_pressed(), i.pointer.secondary_down()));
        if right_pressed && self.input_enabled {
            self.guide = pointer.and_then(|p| self.arrow_at_screen(level, p));
            if self.guide.is_some() {
                events.push(BoardEvent::Guide);
            }
        }
        if !right_down {
            self.guide = None;
        }

        if response.clicked() && self.input_enabled {
            if let Some(id) = response.interact_pointer_pos().and_then(|p| self.arrow_at_screen(level, p)) {
                events.extend(self.click(level, id, now));
            }
        }

        // --- Animations ---
        let mut i = 0;
        while i < self.anims.len() {
            let an = &self.anims[i];
            let t = (now - an.start) / an.dur;
            let vs = &mut self.vis[an.id];
            if t >= 1.0 {
                vs.animating = false;
                vs.offset = 0.0;
                vs.opacity = 1.0;
                self.anims.remove(i);
                continue;
            }
            if an.exit {
                vs.offset = an.dist * (0.3 * t + 0.7 * t * t);
                vs.opacity = if t < 0.6 { 1.0 } else { (1.0 - (t - 0.6) / 0.4) as f32 };
            } else {
                vs.offset = an.dist * (PI * t).sin();
            }
            i += 1;
        }
        if let Some(h) = self.hint {
            if now >= self.hint_until || level.arrows[h].removed {
                self.hint = None;
            }
        }
        if self.coach.is_some_and(|c| level.arrows[c].removed) {
            self.coach = None;
        }
        if self.combo.is_some_and(|(_, _, _, start)| now - start > COMBO_TEXT) {
            self.combo = None;
        }
        let flashing = self
            .vis
            .iter()
            .any(|v| v.flash_until > now || v.jolt_at + JOLT > now || v.freed_at + FREED_PULSE > now);
        let ending = self.finale.is_some_and(|(start, ..)| now - start < SPIN_DELAY + SPIN + 0.1);
        self.spin = None;
        if let Some((start, ..)) = self.finale {
            let t = ((now - start - SPIN_DELAY) / SPIN).clamp(0.0, 1.0);
            if t > 0.0 && t < 1.0 {
                let angle = (t * t * (3.0 - 2.0 * t) * 2.0 * PI) as f32;
                let center = pos2(
                    self.origin.x + level.width as f32 * self.scale / 2.0,
                    self.origin.y + level.height as f32 * self.scale / 2.0,
                );
                self.spin = Some((center, angle.sin(), angle.cos(), 1.0 - 0.2 * (PI * t).sin() as f32));
            }
        }
        let breathing = self.breathe && self.free.iter().any(|f| *f);
        if !self.anims.is_empty()
            || flashing
            || ending
            || breathing
            || self.intro.is_some()
            || self.combo.is_some()
            || self.hint.is_some()
            || self.coach.is_some()
        {
            ui.ctx().request_repaint();
        }

        // --- Dessin ---
        let r = (self.scale * 0.045).max(1.0);
        for y in 0..level.height {
            for x in 0..level.width {
                if !level.mask_at(x, y) {
                    continue;
                }
                let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
                // Fin du niveau : une onde part de la dernière flèche et allume les points au passage.
                let lit = match self.finale {
                    Some((start, cx, cy, far)) => {
                        let d = ((fx - cx) * (fx - cx) + (fy - cy) * (fy - cy)).sqrt();
                        let front = (now - start) / WAVE * (far + 2.0);
                        (1.0 - (d - front).abs() / 1.8).max(0.0) as f32
                    }
                    None => 0.0,
                };
                painter.circle_filled(self.to_screen(fx, fy), r * (1.0 + 0.9 * lit), mix(theme.dot, theme.accent, lit));
            }
        }
        if let Some((start, ..)) = self.finale {
            // Puis le contour de la forme s'allume, et reste allumé jusqu'au niveau suivant.
            let shown = ((now - start - 0.3) / 0.35).clamp(0.0, 1.0) as f32;
            if shown > 0.0 {
                let stroke = Stroke::new((self.scale * 0.07).max(1.5), mix(theme.bg, theme.accent, 0.6 * shown));
                for [a, b] in &self.outline {
                    painter.line_segment([self.to_screen(a.0, a.1), self.to_screen(b.0, b.1)], stroke);
                }
            }
        }
        for a in &level.arrows {
            self.draw_arrow(&painter, a, theme, now);
        }
        self.draw_guide(&painter, level, theme);
        if let Some((x, y, n, start)) = self.combo {
            let t = ((now - start) / COMBO_TEXT).clamp(0.0, 1.0) as f32;
            let pop = 1.0 + 0.35 * (1.0 - (t * 5.0).min(1.0));
            let pos = self.to_screen(x, y) - vec2(0.0, self.scale * (0.7 + 0.9 * t));
            let font = FontId::new((self.scale * 0.55).clamp(17.0, 30.0) * pop, FontFamily::Name("semibold".into()));
            let fade = if t < 0.6 { 1.0 } else { 1.0 - (t - 0.6) / 0.4 };
            painter.text(pos, Align2::CENTER_CENTER, format!("×{n}"), font, theme.star.gamma_multiply(fade));
        }
        events
    }

    fn draw_arrow(&self, painter: &egui::Painter, a: &Arrow, theme: &Theme, now: f64) {
        let vs = &self.vis[a.id];
        if a.removed && !vs.animating {
            return;
        }
        let n = a.cells.len();
        // Ouverture du niveau : le trait se trace de la queue à la tête, puis la tête apparaît.
        let grown = match self.intro {
            Some(start) => ((now - start - vs.delay) / INTRO_DRAW).clamp(0.0, 1.0),
            None => 1.0,
        };
        if grown <= 0.0 {
            return;
        }
        let head_size = ease_out_back(((grown - 0.6) / 0.4).clamp(0.0, 1.0) as f32);
        let (s0, s1) = (vs.offset, vs.offset + (n - 1) as f64 * (grown / 0.6).min(1.0));
        // Sursaut de l'obstacle heurté
        let jolt_t = (now - vs.jolt_at) / JOLT;
        let jolt = if vs.jolt_at > 0.0 && (0.0..1.0).contains(&jolt_t) {
            vs.jolt_dir * (self.scale * 0.14 * (PI * jolt_t).sin() as f32)
        } else {
            Vec2::ZERO
        };
        let pts: Vec<Pos2> = path_cells(a, s0, s1).iter().map(|&(x, y)| self.to_screen(x, y) + jolt).collect();
        let end = pts[pts.len() - 1];
        let line = rounded_polyline(&pts, CORNER_RADIUS * self.scale);

        let flash = vs.flash_until > now;
        let hint = self.hint == Some(a.id);
        let hover = self.hover == Some(a.id) && !a.removed;
        let coach = self.coach == Some(a.id) && !a.removed;
        let base = if flash {
            theme.error
        } else if hint {
            theme.hint
        } else {
            theme.palette[if self.colored { a.color_index as usize % theme.palette.len() } else { 0 }]
        };
        // Pas d'opacité de groupe en egui : on fond la couleur vers celle du fond, ce qui donne
        // le même résultat puisque la flèche ne recouvre jamais une autre flèche.
        let color = mix(theme.bg, base, vs.opacity);
        let width = self.scale * LINE_WIDTH * if hover { 1.3 } else { 1.0 };

        if self.effects && a.removed && s0 > 0.0 {
            // Sillage d'une flèche qui sort : le chemin qu'elle vient de quitter, estompé.
            let trail: Vec<Pos2> =
                path_cells(a, (s0 - TRAIL_LENGTH).max(0.0), s0).iter().map(|&(x, y)| self.to_screen(x, y)).collect();
            let faded = mix(theme.bg, base, 0.3 * vs.opacity);
            stroke_round(painter, rounded_polyline(&trail, CORNER_RADIUS * self.scale), width * 0.55, faded);
        }
        let freed_t = (now - vs.freed_at) / FREED_PULSE;
        if vs.freed_at > 0.0 && (0.0..1.0).contains(&freed_t) && !a.removed {
            // Flèche qui vient d'être libérée : un halo qui enfle puis s'efface.
            let glow = mix(theme.bg, base, 0.34 * (1.0 - freed_t) as f32);
            stroke_round(painter, line.clone(), width * (2.0 + 1.3 * (PI * freed_t).sin() as f32), glow);
        } else if self.breathe && !a.removed && self.free.get(a.id).copied().unwrap_or(false) && grown >= 1.0 {
            // Aide visuelle : les flèches libres respirent doucement.
            let wave = 0.5 + 0.5 * (now * 2.4).sin() as f32;
            stroke_round(painter, line.clone(), width * 2.0, mix(theme.bg, base, 0.1 + 0.16 * wave));
        }

        if hover || hint || coach {
            let pulsing = hint || coach;
            let pulse = if pulsing { 0.5 + 0.5 * (now * 9.0).sin() as f32 } else { 1.0 };
            let glow_base = if hint {
                theme.hint
            } else if coach {
                theme.accent
            } else {
                base
            };
            let strength = if coach && !hint { 0.45 } else { 0.28 };
            let glow = mix(theme.bg, glow_base, strength * vs.opacity);
            stroke_round(painter, line.clone(), width * (2.2 + if pulsing { pulse } else { 0.0 }), glow);
        }
        stroke_round(painter, line, width, color);

        let dir = self.turned(vec2(a.dx as f32, a.dy as f32));
        let perp = self.turned(vec2(-a.dy as f32, a.dx as f32));
        if head_size <= 0.0 {
            return;
        }
        let k = if hover { 1.12 } else { 1.0 } * head_size;
        let s = self.scale;
        let triangle = [
            end + dir * (0.42 * s * k),
            end - dir * (0.10 * s * head_size) + perp * (0.30 * s * k),
            end - dir * (0.10 * s * head_size) - perp * (0.30 * s * k),
        ];
        painter.add(PathShape::convex_polygon(rounded_polygon(&triangle, width * 0.225), color, Stroke::NONE));
    }

    /// Trajectoire de la flèche pointée avec le bouton droit : verte si libre, rouge jusqu'à l'obstacle.
    fn draw_guide(&self, painter: &egui::Painter, level: &Level, theme: &Theme) {
        let Some(id) = self.guide else { return };
        let a = &level.arrows[id];
        if a.removed {
            return;
        }
        let (blocker, free) = level.first_blocker(id);
        let color = if blocker.is_none() { theme.hint } else { theme.error };
        let t = (self.scale * 0.09).max(1.5);
        let (hx, hy) = (a.head().x as f64 + 0.5, a.head().y as f64 + 0.5);
        let (dx, dy) = (a.dx as f64, a.dy as f64);
        let start = self.to_screen(hx + dx * 0.5, hy + dy * 0.5);
        let stop = self.to_screen(hx + dx * (free as f64 + 0.5), hy + dy * (free as f64 + 0.5));
        let total = (stop - start).length();
        let dir = vec2(a.dx as f32, a.dy as f32);
        let mut d = 0.0;
        while d < total {
            let e = (d + 2.0 * t).min(total);
            stroke_round(painter, vec![start + dir * d, start + dir * e], t, color);
            d += 4.5 * t;
        }
        if blocker.is_some() {
            let c = self.to_screen(hx + dx * (free as f64 + 1.0), hy + dy * (free as f64 + 1.0));
            painter.circle_stroke(c, self.scale * 0.32, Stroke::new(t, color));
        }
    }
}

/// Point du trajet de la flèche à l'abscisse curviligne s (en cases), prolongé au-delà de la tête.
fn at(a: &Arrow, s: f64) -> (f64, f64) {
    let n = a.cells.len();
    if s >= (n - 1) as f64 {
        let extra = s - (n - 1) as f64;
        let h = a.head();
        return (h.x as f64 + 0.5 + a.dx as f64 * extra, h.y as f64 + 0.5 + a.dy as f64 * extra);
    }
    let i = s.floor() as usize;
    let f = s - i as f64;
    let (p, q) = (a.cells[i], a.cells[i + 1]);
    (p.x as f64 + 0.5 + (q.x - p.x) as f64 * f, p.y as f64 + 0.5 + (q.y - p.y) as f64 * f)
}

/// Points du trajet de la flèche entre les abscisses s0 et s1 : les deux bouts et les centres de
/// cases traversés entre eux.
fn path_cells(a: &Arrow, s0: f64, s1: f64) -> Vec<(f64, f64)> {
    let n = a.cells.len();
    let mut cells = vec![at(a, s0)];
    let mut k = s0.floor() as usize + 1;
    while (k as f64) < s1 && k <= n - 1 {
        cells.push(at(a, k as f64));
        k += 1;
    }
    cells.push(at(a, s1));
    cells
}

/// Arrivée avec un léger dépassement, pour une apparition qui « rebondit ».
fn ease_out_back(t: f32) -> f32 {
    let u = t - 1.0;
    1.0 + 2.70158 * u * u * u + 1.70158 * u * u
}

/// Ligne brisée dont les angles sont remplacés par des courbes de Bézier quadratiques.
fn rounded_polyline(pts: &[Pos2], radius: f32) -> Vec<Pos2> {
    let mut out = Vec::with_capacity(pts.len() * 8);
    let push = |out: &mut Vec<Pos2>, p: Pos2| {
        if out.last().is_none_or(|l: &Pos2| l.distance(p) > 0.05) {
            out.push(p);
        }
    };
    push(&mut out, pts[0]);
    for i in 1..pts.len() - 1 {
        let (din, dout) = (pts[i] - pts[i - 1], pts[i + 1] - pts[i]);
        let (li, lo) = (din.length(), dout.length());
        if li < 0.01 || lo < 0.01 || (din.x * dout.y - din.y * dout.x).abs() < 0.001 * li * lo {
            push(&mut out, pts[i]);
            continue;
        }
        let r = radius.min(li / 2.0).min(lo / 2.0);
        let a = pts[i] - din / li * r;
        let b = pts[i] + dout / lo * r;
        push(&mut out, a);
        const STEPS: usize = 10;
        for s in 1..=STEPS {
            let t = s as f32 / STEPS as f32;
            let u = 1.0 - t;
            let p = a.to_vec2() * (u * u) + pts[i].to_vec2() * (2.0 * u * t) + b.to_vec2() * (t * t);
            push(&mut out, p.to_pos2());
        }
    }
    push(&mut out, pts[pts.len() - 1]);
    out
}

/// Trait épais aux extrémités arrondies.
fn stroke_round(painter: &egui::Painter, pts: Vec<Pos2>, width: f32, color: Color32) {
    let (first, last) = (pts[0], pts[pts.len() - 1]);
    painter.circle_filled(first, width / 2.0, color);
    if pts.len() >= 2 {
        painter.circle_filled(last, width / 2.0, color);
        painter.add(PathShape::line(pts, Stroke::new(width, color)));
    }
}

/// Polygone convexe « gonflé » de `r`, donc aux sommets arrondis.
fn rounded_polygon(v: &[Pos2], r: f32) -> Vec<Pos2> {
    let n = v.len();
    let centroid = v.iter().fold(Vec2::ZERO, |acc, p| acc + p.to_vec2()) / n as f32;
    let normal = |i: usize| {
        let (p, q) = (v[i], v[(i + 1) % n]);
        let e = q - p;
        let mut nrm = vec2(e.y, -e.x).normalized();
        let mid = (p.to_vec2() + q.to_vec2()) / 2.0;
        if nrm.dot(mid - centroid) < 0.0 {
            nrm = -nrm;
        }
        nrm
    };
    let mut out = Vec::with_capacity(n * 7);
    for i in 0..n {
        let n0 = normal((i + n - 1) % n);
        let n1 = normal(i);
        let a0 = n0.y.atan2(n0.x);
        let mut da = n1.y.atan2(n1.x) - a0;
        while da > std::f32::consts::PI {
            da -= std::f32::consts::TAU;
        }
        while da < -std::f32::consts::PI {
            da += std::f32::consts::TAU;
        }
        const STEPS: usize = 6;
        for s in 0..=STEPS {
            let ang = a0 + da * s as f32 / STEPS as f32;
            out.push(v[i] + vec2(ang.cos(), ang.sin()) * r);
        }
    }
    out
}
