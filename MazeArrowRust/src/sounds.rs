//! Petits sons synthétisés à la première utilisation (aucun fichier audio embarqué). Cinq jeux de
//! sons au choix ; chacun est fabriqué quand on s'en sert pour la première fois.

use std::f64::consts::PI;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const RATE: u32 = 44_100;
const SCALE: [i32; 8] = [0, 2, 4, 7, 9, 12, 14, 16];

/// Jeux de sons proposés dans les options, dans l'ordre du réglage `SoundSet`.
pub const SET_NAMES: [(&str, &str); 5] =
    [("Marimba", "Marimba"), ("Goutte", "Drop"), ("Carillon", "Chime"), ("Harpe", "Harp"), ("Classique", "Classic")];
const CLASSIC: usize = 4;

struct Bank {
    pops: Vec<Vec<u8>>,
    error: Vec<u8>,
    win: Vec<u8>,
}

static BANKS: [OnceLock<Bank>; 5] = [const { OnceLock::new() }; 5];
static ENABLED: AtomicBool = AtomicBool::new(true);
static SET: AtomicUsize = AtomicUsize::new(0);

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

/// Choisit le jeu de sons (indice de `SET_NAMES`).
pub fn set_kind(kind: usize) {
    SET.store(kind.min(SET_NAMES.len() - 1), Ordering::Relaxed);
}

/// Note du jeu `kind`, de fréquence `f`, à l'instant `t` : son timbre, attaque et extinction comprises.
fn voice(kind: usize, f: f64, t: f64) -> f64 {
    let w = 2.0 * PI * f * t;
    match kind {
        // Marimba : bois frappé, fondamentale chaude et harmonique aiguë qui s'éteint tout de suite.
        0 => (t / 0.003).min(1.0) * (w.sin() * (-t * 11.0).exp() + 0.35 * (4.0 * w).sin() * (-t * 45.0).exp()) * 0.42,
        // Goutte d'eau : note ronde qui remonte un peu, attaque douce.
        1 => {
            let glide = 1.0 + 0.35 * (1.0 - (-t * 30.0).exp());
            (t / 0.012).min(1.0) * (w * glide).sin() * (-t * 14.0).exp() * 0.5
        }
        // Carillon : lame métallique douce, longue résonance.
        2 => {
            (t / 0.002).min(1.0)
                * (w.sin() * (-t * 7.0).exp()
                    + 0.22 * (2.76 * w).sin() * (-t * 30.0).exp()
                    + 0.10 * (5.4 * w).sin() * (-t * 60.0).exp())
                * 0.38
        }
        // Harpe : corde pincée feutrée, les harmoniques s'éteignent d'autant plus vite qu'elles sont aiguës.
        _ => {
            let sum: f64 = (1..=5).map(|n| (n as f64 * w).sin() / (n * n) as f64 * (-t * (5.0 + 4.0 * n as f64)).exp()).sum();
            (t / 0.004).min(1.0) * sum * 0.45
        }
    }
}

fn bank() -> &'static Bank {
    let kind = SET.load(Ordering::Relaxed);
    BANKS[kind].get_or_init(|| if kind == CLASSIC { classic_bank() } else { voiced_bank(kind) })
}

/// Jeu de sons bâti sur un timbre : huit notes montantes pour les sorties, deux notes graves
/// descendantes pour l'erreur, un arpège pour la victoire.
fn voiced_bank(kind: usize) -> Bank {
    // Note de départ et durée d'une note, selon le timbre.
    let (base, length) = [(261.63, 0.45), (196.0, 0.35), (329.63, 0.7), (220.0, 0.7)][kind];
    let pitch = move |st: i32| base * 2f64.powf(st as f64 / 12.0);
    Bank {
        pops: SCALE.iter().map(|&st| make(length, move |t| voice(kind, pitch(st), t))).collect(),
        error: make(0.4, move |t| {
            let second = if t >= 0.11 { voice(kind, pitch(-8), t - 0.11) } else { 0.0 };
            (voice(kind, pitch(-5), t) + second) * 0.8
        }),
        win: make(1.4, move |t| {
            let mut s = 0.0;
            for (i, st) in [0, 4, 7, 12].iter().enumerate() {
                let lt = t - i as f64 * 0.12;
                if lt >= 0.0 {
                    s += voice(kind, pitch(*st + 12), lt);
                }
            }
            s * 0.6
        }),
    }
}

/// Les sons d'origine : un « pop » sec dont la hauteur glisse vers le haut.
fn classic_bank() -> Bank {
    Bank {
        pops: SCALE
            .iter()
            .map(|&st| {
                make(0.13, move |t| {
                    let f0 = 392.0 * 2f64.powf(st as f64 / 12.0);
                    let phase = 2.0 * PI * (f0 * t + f0 * 0.5 * t * t / 0.13 * 0.5);
                    phase.sin() * (-t * 26.0).exp() * (t / 0.004).min(1.0) * 0.45
                })
            })
            .collect(),
        error: make(0.18, |t| {
            let phase = 2.0 * PI * (150.0 * t - 180.0 * t * t);
            (phase.sin() + 0.3 * (phase * 2.0).sin()) * (-t * 16.0).exp() * (t / 0.004).min(1.0) * 0.45
        }),
        win: make(0.9, |t| {
            let notes = [523.25, 659.25, 783.99, 1046.5];
            let mut s = 0.0;
            for (i, n) in notes.iter().enumerate() {
                let lt = t - i as f64 * 0.11;
                if lt >= 0.0 {
                    s += (2.0 * PI * n * lt).sin() * (-lt * 6.0).exp() * (lt / 0.004).min(1.0);
                }
            }
            s * 0.22
        }),
    }
}

pub fn pop(combo: i32) {
    let b = bank();
    play(&b.pops[(combo.max(0) as usize).min(b.pops.len() - 1)]);
}

pub fn error() {
    play(&bank().error);
}

pub fn win() {
    play(&bank().win);
}

fn play(wav: &'static [u8]) {
    if ENABLED.load(Ordering::Relaxed) {
        crate::win::play_wav(wav);
    }
}

/// Fabrique un WAV PCM 16 bits mono à partir d'une fonction du temps.
fn make(seconds: f64, f: impl Fn(f64) -> f64) -> Vec<u8> {
    let n = (seconds * RATE as f64) as u32;
    let mut w = Vec::with_capacity(44 + n as usize * 2);
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + n * 2).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&RATE.to_le_bytes());
    w.extend_from_slice(&(RATE * 2).to_le_bytes());
    w.extend_from_slice(&2u16.to_le_bytes());
    w.extend_from_slice(&16u16.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(n * 2).to_le_bytes());
    for i in 0..n {
        let fade = ((n - i) as f64 / (RATE as f64 * 0.01)).min(1.0);
        let v = (f(i as f64 / RATE as f64) * fade).clamp(-1.0, 1.0);
        w.extend_from_slice(&((v * i16::MAX as f64) as i16).to_le_bytes());
    }
    w
}
