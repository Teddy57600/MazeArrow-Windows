//! Petits sons synthétisés au démarrage (aucun fichier audio embarqué), identiques à la version .NET.

use std::f64::consts::PI;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

const RATE: u32 = 44_100;
const SCALE: [i32; 8] = [0, 2, 4, 7, 9, 12, 14, 16];

struct Bank {
    pops: Vec<Vec<u8>>,
    error: Vec<u8>,
    win: Vec<u8>,
}

static BANK: OnceLock<Bank> = OnceLock::new();
static ENABLED: AtomicBool = AtomicBool::new(true);

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

fn bank() -> &'static Bank {
    BANK.get_or_init(|| Bank {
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
    })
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
