//! A development aid: `TESSERA_SCREENSHOT=shot.png` saves the window as a PNG after a moment
//! and quits, so the look can be checked without a person at the screen.
//! `TESSERA_SCREENSHOT=shot.png:12` first places 12 pieces, each at the spot that clears the
//! most, `TESSERA_SEED` fixes the seed, and `TESSERA_WINDOW=540x1100` sets the window size.

use macroquad::prelude::get_screen_data;

use crate::core::board::{positions, Lines};
use crate::core::{Game, TRAY};

pub struct Shot {
    path: String,
    moves: u32,
    frames: u32,
}

impl Shot {
    pub fn from_env() -> Option<Self> {
        let v = std::env::var("TESSERA_SCREENSHOT").ok()?;
        let (path, moves) = match v.rsplit_once(':') {
            Some((p, n)) if n.parse::<u32>().is_ok() => (p.to_owned(), n.parse().unwrap()),
            _ => (v, 0),
        };
        Some(Self {
            path,
            moves,
            frames: 0,
        })
    }

    pub fn window() -> Option<(i32, i32)> {
        let v = std::env::var("TESSERA_WINDOW").ok()?;
        let (w, h) = v.split_once('x')?;
        Some((w.parse().ok()?, h.parse().ok()?))
    }

    pub fn seed() -> Option<u64> {
        std::env::var("TESSERA_SEED").ok()?.parse().ok()
    }

    /// Plays the requested moves, one a frame.
    pub fn play(&mut self, game: &mut Game) {
        if self.moves == 0 || game.is_over() {
            return;
        }
        self.moves -= 1;
        for slot in 0..TRAY {
            let Some(s) = game.shape(slot) else { continue };
            let bits = game.board.bits();
            let best = positions(bits, s).max_by_key(|&(_, _, m)| Lines::of(bits | m).count());
            if let Some((x, y, _)) = best {
                game.try_place(slot, x as i32, y as i32);
                return;
            }
        }
    }

    /// Call after drawing. Returns true once the shot is saved and the game should quit.
    pub fn after_frame(&mut self) -> bool {
        self.frames += 1;
        if self.moves > 0 || self.frames < 40 {
            return false;
        }
        get_screen_data().export_png(&self.path);
        true
    }
}
