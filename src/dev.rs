//! A development aid: `TESSERA_SCREENSHOT=shot.png` saves the window as a PNG after a moment
//! and quits, so the look can be checked without a person at the screen.
//! `TESSERA_SCREENSHOT=shot.png:12` first places 12 pieces, each at the spot that clears the
//! most, `TESSERA_PAUSED=1` pauses, and `shot.png:12:5` takes the shot 5 frames after the last one (40 by default), `TESSERA_SEED` fixes the seed, `TESSERA_WINDOW=540x1100` sets the window size, and
//! `TESSERA_MENU` opens a menu screen (see [`Shot::menu`]).

use macroquad::prelude::get_screen_data;

use crate::core::board::{positions, Lines};
use crate::core::{Game, TRAY};

pub struct Shot {
    path: String,
    moves: u32,
    /// Frames to wait after the last move.
    wait: u32,
    frame: u32,
}

/// Frames between the next-to-last move and the last, so the earlier effects are done.
const SETTLE: u32 = 90;

impl Shot {
    pub fn from_env() -> Option<Self> {
        let v = std::env::var("TESSERA_SCREENSHOT").ok()?;
        let mut parts = v.split(':');
        let path = parts.next()?.to_owned();
        let mut num = |d| parts.next().and_then(|n| n.parse().ok()).unwrap_or(d);
        let moves = num(0);
        let wait = num(40);
        Some(Self {
            path,
            moves,
            wait,
            frame: 0,
        })
    }

    pub fn window() -> Option<(i32, i32)> {
        let v = std::env::var("TESSERA_WINDOW").ok()?;
        let (w, h) = v.split_once('x')?;
        Some((w.parse().ok()?, h.parse().ok()?))
    }

    /// `TESSERA_MENU=gallery`, `themes`, `stats` or `watch` opens that screen at start.
    pub fn menu() -> Option<String> {
        std::env::var("TESSERA_MENU").ok()
    }

    pub fn seed() -> Option<u64> {
        std::env::var("TESSERA_SEED").ok()?.parse().ok()
    }

    /// Plays all but the last move at once, then the last on its own. Returns whether the
    /// title screen should be skipped (when there are moves to show).
    pub fn play(&mut self, game: &mut Game) -> bool {
        self.frame += 1;
        if self.frame == 1 {
            for _ in 1..self.moves {
                place_one(game);
            }
        } else if self.frame == SETTLE && self.moves > 0 {
            place_one(game);
        }
        if std::env::var_os("TESSERA_PAUSED").is_some() && self.frame == 2 {
            game.toggle_pause();
        }
        self.moves > 0
    }

    /// Call after drawing. Returns true once the shot is saved and the game should quit.
    pub fn after_frame(&mut self) -> bool {
        let last = if self.moves > 0 { SETTLE } else { 0 };
        if self.frame < last + self.wait {
            return false;
        }
        get_screen_data().export_png(&self.path);
        true
    }
}

/// Places a piece at the spot that clears the most.
fn place_one(game: &mut Game) {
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
