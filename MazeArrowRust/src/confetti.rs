//! Animation de victoire : une gerbe de confettis part du plateau, monte, puis retombe.

use crate::game::DotNetRandom;
use crate::theme::Theme;
use eframe::egui::epaint::PathShape;
use eframe::egui::{self, Color32, Id, LayerId, Order, Rect, Stroke, vec2};

const DURATION: f32 = 2.8;
const FADE: f32 = 0.7; // durée du fondu final
const COUNT: usize = 140;
const DRAG: f32 = 1.5; // freinage de l'air
const GRAVITY: f32 = 0.9; // en hauteurs de plateau par seconde² ; freinée elle aussi, d'où une chute lente

struct Piece {
    /// Vitesse de départ, en hauteurs de plateau par seconde.
    velocity: egui::Vec2,
    size: f32,
    color: usize,
    spin: f32,
    flip: f32,
    phase: f32,
}

pub struct Confetti {
    start: f64,
    pieces: Vec<Piece>,
}

impl Confetti {
    /// `seed` rend la gerbe reproductible pour un niveau donné.
    pub fn new(seed: i32, now: f64) -> Self {
        let mut rnd = DotNetRandom::new(seed);
        let mut next = |min: f32, max: f32| min + (max - min) * rnd.next_double() as f32;
        let pieces = (0..COUNT)
            .map(|_| {
                // Vers le haut, dans un large éventail.
                let angle = next(-170.0, -10.0).to_radians();
                let speed = next(0.55, 1.45);
                Piece {
                    velocity: vec2(angle.cos(), angle.sin()) * speed,
                    size: next(9.0, 16.0),
                    color: next(0.0, 64.0) as usize,
                    spin: next(-7.0, 7.0),
                    flip: next(4.0, 11.0),
                    phase: next(0.0, std::f32::consts::TAU),
                }
            })
            .collect();
        Self { start: now, pieces }
    }

    /// Dessine les confettis par-dessus tout le reste. Renvoie false quand l'animation est finie.
    pub fn draw(&self, ctx: &egui::Context, board: Rect, theme: &Theme, now: f64) -> bool {
        let t = (now - self.start) as f32;
        if t >= DURATION {
            return false;
        }
        let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("confettis")));
        let mut colors: Vec<Color32> = theme.palette.to_vec();
        colors.extend([theme.star, theme.accent, theme.hint]);
        let opacity = ((DURATION - t) / FADE).clamp(0.0, 1.0);
        let origin = board.center();
        let unit = board.height();
        let travel = (1.0 - (-DRAG * t).exp()) / DRAG;

        for p in &self.pieces {
            // Vitesse freinée par l'air : le confetti monte, plane, puis descend à vitesse constante.
            let fall = GRAVITY / DRAG;
            let offset = vec2(p.velocity.x, p.velocity.y - fall) * travel + vec2(0.0, fall * t);
            let center = origin + offset * unit;
            if center.y > board.bottom() + 20.0 {
                continue;
            }
            // Un petit rectangle qui tourne sur lui-même et se présente tantôt de face, tantôt de profil.
            let (sin, cos) = (p.spin * t + p.phase).sin_cos();
            let half_w = p.size / 2.0 * (p.flip * t + p.phase).cos().abs().max(0.15);
            let half_h = p.size * 0.3;
            let (ux, uy) = (vec2(cos, sin) * half_w, vec2(-sin, cos) * half_h);
            let quad = vec![center - ux - uy, center + ux - uy, center + ux + uy, center - ux + uy];
            let color = colors[p.color % colors.len()].gamma_multiply(opacity);
            painter.add(PathShape::convex_polygon(quad, color, Stroke::NONE));
        }
        ctx.request_repaint();
        true
    }
}
