//! Motion that answers the player's actions: cleared tiles lifting off, a placed piece
//! settling into the bed, a dropped piece gliding back to its tray, score popups and a score
//! counter that counts up. There is no ambient motion.
//!
//! With reduced motion on, nothing moves: tiles vanish as they clear, pieces snap back,
//! popups appear in place and the score jumps.
//!
//! Positions on the board are kept in cells, so a resize mid-animation is harmless.

use macroquad::math::{vec2, Vec2};

use crate::core::{score, Event, Game, Lines, SIZE};
use crate::theme::{self, Palette, THEMES};

/// How long one cleared tile takes to lift off and fade.
pub const LIFT_TIME: f32 = 0.5;
/// The delay across a cleared line, from its first tile to its last: the strip peels off.
pub const LIFT_SWEEP: f32 = 0.2;
/// How long a placed piece takes to press into the bed.
pub const SETTLE_TIME: f32 = 0.15;
/// How long a dropped piece takes to glide back to its slot.
pub const GLIDE_TIME: f32 = 0.2;
/// How long a popup stays.
pub const POPUP_TIME: f32 = 1.1;

/// A cleared tile lifting off the bed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lifting {
    pub x: u8,
    pub y: u8,
    pub glaze: u8,
    /// A gilded tile, lifting off in gold.
    pub gold: bool,
    /// Seconds since the clear, less its place in the sweep: below 0 it hasn't started.
    pub age: f32,
}

impl Lifting {
    /// 0 to 1 through its lift.
    pub fn progress(&self) -> f32 {
        (self.age / LIFT_TIME).clamp(0.0, 1.0)
    }
}

/// A piece going back to tray slot `slot` from `from`, its top-left on screen at board size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glide {
    pub slot: usize,
    pub from: Vec2,
    pub age: f32,
}

impl Glide {
    pub fn progress(&self) -> f32 {
        ease_out(self.age / GLIDE_TIME)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Popup {
    pub text: String,
    /// Where it appears, in board cells.
    pub at: Vec2,
    pub age: f32,
    /// A combo callout, drawn larger.
    pub big: bool,
    /// How hot the combo is, 0 to 1: a hotter popup is drawn bigger and warmer.
    pub heat: f32,
}

impl Popup {
    /// How far it has risen, in cells.
    pub fn rise(&self, reduced: bool) -> f32 {
        if reduced {
            0.0
        } else {
            ease_out(self.age / POPUP_TIME) * 0.8
        }
    }

    /// How much bigger than its size it is drawn: hot popups burst in and settle. Always
    /// 1 with reduced motion.
    pub fn pop(&self, reduced: bool) -> f32 {
        if reduced || self.heat == 0.0 {
            1.0
        } else {
            let t = (self.age / POP_TIME).min(1.0);
            1.0 + 0.35 * self.heat * (1.0 - ease_out(t))
        }
    }

    /// Its opacity: fully there, then fading over the last third.
    pub fn opacity(&self) -> f32 {
        ((1.0 - self.age / POPUP_TIME) * 3.0).clamp(0.0, 1.0)
    }
}

/// How long a hot popup takes to settle from its burst.
const POP_TIME: f32 = 0.25;
/// The streak at which popups are as hot as they get.
const HOT_STREAK: u32 = 8;

/// How hot a streak is, 0 for the first clear up to 1 at [`HOT_STREAK`].
pub fn heat(streak: u32) -> f32 {
    (streak.saturating_sub(1) as f32 / (HOT_STREAK - 1) as f32).min(1.0)
}

/// How long the studio takes to wash into a new theme.
const THEME_FADE: f32 = 1.2;

/// 0..1 → 0..1, fast then slow.
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t)
}

pub struct Fx {
    pub reduced: bool,
    pub lifting: Vec<Lifting>,
    /// Placed cells pressing in: `(x, y, age)`.
    settling: Vec<(u8, u8, f32)>,
    pub glides: Vec<Glide>,
    pub popups: Vec<Popup>,
    /// The score as shown: it counts up to the real one.
    shown: f32,
    /// The theme games start in.
    home: usize,
    /// The theme the studio is in, the one it's moving from, and how far along, 0 to 1.
    theme: usize,
    from_theme: usize,
    theme_fade: f32,
    /// Whether the studio moved into a new theme since `take_theme_change` last asked.
    theme_changed: bool,
}

impl Fx {
    pub fn new(reduced: bool) -> Self {
        Self {
            reduced,
            lifting: Vec::new(),
            settling: Vec::new(),
            glides: Vec::new(),
            popups: Vec::new(),
            shown: 0.0,
            home: 0,
            theme: 0,
            from_theme: 0,
            theme_fade: 1.0,
            theme_changed: false,
        }
    }

    pub fn set_reduced(&mut self, reduced: bool) {
        self.reduced = reduced;
        if reduced {
            self.lifting.clear();
            self.settling.clear();
            self.glides.clear();
        }
    }

    pub fn handle(&mut self, event: &Event) {
        match *event {
            Event::Placed { shape, x, y, .. } if !self.reduced => {
                let s = &crate::core::shape::SHAPES[shape as usize];
                for (dx, dy) in s.offsets() {
                    self.settling.push(((x as u8) + dx, (y as u8) + dy, 0.0));
                }
            }
            Event::Cleared {
                lines,
                streak,
                bonus,
                clean,
                gilt,
                glazes,
            } => {
                if !self.reduced {
                    self.lift(lines, &glazes, gilt);
                }
                let at = centre(lines);
                let heat = heat(streak);
                self.popups.push(Popup {
                    text: format!("+{bonus}"),
                    at,
                    age: 0.0,
                    big: false,
                    heat,
                });
                if streak > 1 {
                    self.popups.push(Popup {
                        text: format!("Combo ×{}", score::multiplier(streak)),
                        at: at + vec2(0.0, 1.0),
                        age: 0.0,
                        big: true,
                        heat,
                    });
                }
                // One callout above the points: a clean bed, then gold, then a crossing.
                let gilded = gilt.count_ones();
                let callout = if clean {
                    Some(("Clean bed".to_string(), true))
                } else if gilded > 0 {
                    Some((format!("Gilded ×{}", 1 + gilded), true))
                } else if lines.rows != 0 && lines.cols != 0 {
                    Some(("Crossed".to_string(), false))
                } else {
                    None
                };
                if let Some((text, big)) = callout {
                    self.popups.push(Popup {
                        text,
                        at: at - vec2(0.0, 1.0),
                        age: 0.0,
                        big,
                        heat: 0.0,
                    });
                }
            }
            Event::Restarted => {
                self.lifting.clear();
                self.settling.clear();
                self.glides.clear();
                self.popups.clear();
                self.shown = 0.0;
                // A new panel, back in its home theme.
                self.theme = self.home;
                self.from_theme = self.home;
                self.theme_fade = 1.0;
            }
            _ => {}
        }
    }

    /// Every tile in the cleared lines lifts off, in a sweep along its line.
    fn lift(&mut self, lines: Lines, glazes: &[u8; SIZE * SIZE], gilt: u64) {
        let m = lines.mask();
        for (i, &glaze) in glazes.iter().enumerate() {
            if m >> i & 1 == 0 {
                continue;
            }
            let (x, y) = ((i % SIZE) as u8, (i / SIZE) as u8);
            let along_row = lines.rows >> y & 1 == 1;
            let along_col = lines.cols >> x & 1 == 1;
            let k = |p: u8| p as f32 / (SIZE - 1) as f32 * LIFT_SWEEP;
            let delay = match (along_row, along_col) {
                (true, true) => k(x).min(k(y)),
                (true, false) => k(x),
                _ => k(y),
            };
            self.lifting.push(Lifting {
                x,
                y,
                glaze,
                gold: gilt >> i & 1 == 1,
                age: -delay,
            });
        }
    }

    /// A dropped piece goes back to its slot from `from`.
    pub fn glide(&mut self, slot: usize, from: Vec2) {
        if !self.reduced {
            self.glides.push(Glide {
                slot,
                from,
                age: 0.0,
            });
        }
    }

    pub fn update(&mut self, dt: f32, game: &Game) {
        self.update_theme(dt, game.score);
        for l in &mut self.lifting {
            l.age += dt;
        }
        self.lifting.retain(|l| l.age < LIFT_TIME);
        for s in &mut self.settling {
            s.2 += dt;
        }
        self.settling.retain(|s| s.2 < SETTLE_TIME);
        for g in &mut self.glides {
            g.age += dt;
        }
        self.glides.retain(|g| g.age < GLIDE_TIME);
        for p in &mut self.popups {
            p.age += dt;
        }
        self.popups.retain(|p| p.age < POPUP_TIME);

        let target = game.score as f32;
        if self.reduced || target < self.shown {
            self.shown = target;
        } else {
            // Most of the way in about a third of a second, and never slower than 400 a second.
            let step = ((target - self.shown) * (1.0 - (-dt * 9.0).exp())).max(400.0 * dt);
            self.shown = (self.shown + step).min(target);
        }
    }

    /// Moves to the theme for `score` when it passes a milestone, naming the new one.
    fn update_theme(&mut self, dt: f32, score: u32) {
        let target = theme::in_play(self.home, score);
        if target != self.theme {
            // Mid-fade, the wash restarts from the theme that was fading in.
            self.from_theme = self.theme;
            self.theme = target;
            self.theme_fade = 0.0;
            self.theme_changed = true;
            self.popups.push(Popup {
                text: THEMES[target].name.to_string(),
                at: vec2(SIZE as f32 / 2.0, SIZE as f32 / 2.0 - 1.5),
                age: 0.0,
                big: true,
                heat: 0.0,
            });
        }
        self.theme_fade = if self.reduced {
            1.0
        } else {
            (self.theme_fade + dt / THEME_FADE).min(1.0)
        };
    }

    /// Sets the theme games start in. Before a game is under way (`score` 0), the studio
    /// washes straight into it, quietly.
    pub fn set_home(&mut self, home: usize, score: u32) {
        self.home = home;
        if score == 0 && self.theme != home {
            self.from_theme = self.theme;
            self.theme = home;
            self.theme_fade = if self.reduced { 1.0 } else { 0.0 };
        }
    }

    /// The theme the studio is in.
    #[cfg(test)]
    pub fn theme(&self) -> usize {
        self.theme
    }

    /// Whether the studio moved into a new theme since the last call, for its chime.
    pub fn take_theme_change(&mut self) -> bool {
        std::mem::take(&mut self.theme_changed)
    }

    /// The palette to draw with: the studio's theme, or a blend while it washes in.
    pub fn palette(&self) -> Palette {
        let to = &THEMES[self.theme].palette;
        THEMES[self.from_theme]
            .palette
            .blend(to, ease_out(self.theme_fade))
    }

    /// The score to show.
    pub fn score(&self) -> u32 {
        self.shown.round() as u32
    }

    /// How big a placed tile is drawn: a touch large as it lands, pressing in to 1.
    pub fn settle_scale(&self, x: usize, y: usize) -> f32 {
        self.settling
            .iter()
            .find(|s| s.0 as usize == x && s.1 as usize == y)
            .map_or(1.0, |s| 1.0 + 0.1 * (1.0 - ease_out(s.2 / SETTLE_TIME)))
    }

    /// The glide back to `slot`, while one is under way.
    pub fn glide_to(&self, slot: usize) -> Option<&Glide> {
        self.glides.iter().find(|g| g.slot == slot)
    }
}

/// The middle of the cleared cells, in board cells.
fn centre(lines: Lines) -> Vec2 {
    let m = lines.mask();
    let (mut sum, mut n) = (Vec2::ZERO, 0.0);
    for i in 0..SIZE * SIZE {
        if m >> i & 1 == 1 {
            sum += vec2((i % SIZE) as f32 + 0.5, (i / SIZE) as f32 + 0.5);
            n += 1.0;
        }
    }
    if n > 0.0 {
        sum / n
    } else {
        Vec2::splat(SIZE as f32 / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clear(rows: u8, cols: u8, streak: u32) -> Event {
        Event::Cleared {
            lines: Lines { rows, cols },
            streak,
            bonus: 10,
            clean: false,
            gilt: 0,
            glazes: [3; SIZE * SIZE],
        }
    }

    fn run(fx: &mut Fx, game: &Game, seconds: f32) {
        let mut t = 0.0;
        while t < seconds {
            fx.update(1.0 / 60.0, game);
            t += 1.0 / 60.0;
        }
    }

    #[test]
    fn a_cleared_row_peels_off_from_one_end_and_is_gone_after() {
        let game = Game::new(1, 0);
        let mut fx = Fx::new(false);
        fx.handle(&clear(1 << 2, 0, 1));
        assert_eq!(fx.lifting.len(), 8);
        let first = fx.lifting.iter().find(|l| l.x == 0).unwrap();
        let last = fx.lifting.iter().find(|l| l.x == 7).unwrap();
        assert!(first.age > last.age);
        assert!(fx.lifting.iter().all(|l| l.y == 2 && l.glaze == 3));
        run(&mut fx, &game, LIFT_TIME + LIFT_SWEEP + 0.05);
        assert!(fx.lifting.is_empty());
    }

    #[test]
    fn a_crossing_row_and_column_lift_their_shared_tile_once() {
        let mut fx = Fx::new(false);
        fx.handle(&clear(1, 1, 1));
        assert_eq!(fx.lifting.len(), 15);
    }

    #[test]
    fn a_combo_gets_a_callout() {
        let mut fx = Fx::new(false);
        fx.handle(&clear(1, 0, 1));
        assert_eq!(fx.popups.len(), 1);
        fx.handle(&clear(1, 0, 3));
        assert!(fx.popups.iter().any(|p| p.big && p.text == "Combo ×6"));
    }

    #[test]
    fn a_milestone_washes_the_studio_into_the_next_theme_and_names_it() {
        let mut game = Game::new(1, 0);
        let mut fx = Fx::new(false);
        fx.update(0.016, &game);
        assert_eq!(fx.palette(), THEMES[0].palette);
        game.score = THEMES[1].from;
        fx.update(0.016, &game);
        assert!(fx.popups.iter().any(|p| p.text == THEMES[1].name));
        assert!(fx.take_theme_change());
        assert!(!fx.take_theme_change());
        // Partway: neither the old theme nor the new.
        let mid = fx.palette();
        assert!(mid != THEMES[0].palette && mid != THEMES[1].palette);
        run(&mut fx, &game, THEME_FADE);
        assert_eq!(fx.palette(), THEMES[1].palette);
        // A new panel is back in its home theme, at once.
        fx.handle(&Event::Restarted);
        game.score = 0;
        fx.update(0.016, &game);
        assert_eq!(fx.palette(), THEMES[0].palette);
    }

    #[test]
    fn a_game_starts_in_its_home_theme_and_moves_on_past_it() {
        let mut game = Game::new(1, 0);
        let mut fx = Fx::new(true);
        fx.set_home(3, 0);
        fx.update(0.016, &game);
        assert_eq!((fx.theme(), fx.palette()), (3, THEMES[3].palette));
        // No chime or name for choosing it.
        assert!(!fx.take_theme_change() && fx.popups.is_empty());
        game.score = THEMES[2].from;
        fx.update(0.016, &game);
        assert_eq!(fx.theme(), 3);
        game.score = THEMES[4].from;
        fx.update(0.016, &game);
        assert_eq!(fx.theme(), 4);
        fx.handle(&Event::Restarted);
        game.score = 0;
        fx.update(0.016, &game);
        assert_eq!(fx.theme(), 3);
    }

    #[test]
    fn with_reduced_motion_the_theme_changes_at_once() {
        let mut game = Game::new(1, 0);
        let mut fx = Fx::new(true);
        game.score = THEMES[2].from;
        fx.update(0.016, &game);
        assert_eq!(fx.palette(), THEMES[2].palette);
    }

    #[test]
    fn a_longer_streak_makes_hotter_popups_that_burst_in() {
        assert_eq!(heat(1), 0.0);
        assert!(heat(2) > 0.0 && heat(2) < heat(5));
        assert_eq!((heat(HOT_STREAK), heat(40)), (1.0, 1.0));
        let mut fx = Fx::new(false);
        fx.handle(&clear(1, 0, HOT_STREAK));
        let combo = fx.popups.iter().find(|p| p.big).unwrap();
        assert!(combo.pop(false) > 1.3);
        assert_eq!(combo.pop(true), 1.0);
        let settled = Popup {
            age: POP_TIME,
            ..combo.clone()
        };
        assert_eq!(settled.pop(false), 1.0);
    }

    #[test]
    fn reduced_motion_moves_nothing() {
        let game = Game::new(1, 0);
        let mut fx = Fx::new(true);
        fx.handle(&clear(1, 0, 2));
        fx.handle(&Event::Placed {
            slot: 0,
            shape: 0,
            x: 3,
            y: 3,
        });
        fx.glide(1, vec2(10.0, 10.0));
        assert!(fx.lifting.is_empty() && fx.glides.is_empty());
        assert_eq!(fx.settle_scale(3, 3), 1.0);
        // The popups still say what happened, without rising.
        assert_eq!(fx.popups.len(), 2);
        assert_eq!(fx.popups[0].rise(true), 0.0);
        let mut g = game;
        g.score = 500;
        fx.update(0.016, &g);
        assert_eq!(fx.score(), 500);
    }

    #[test]
    fn the_score_counts_up_and_arrives() {
        let mut game = Game::new(1, 0);
        let mut fx = Fx::new(false);
        game.score = 300;
        fx.update(1.0 / 60.0, &game);
        assert!(fx.score() > 0 && fx.score() < 300);
        run(&mut fx, &game, 1.5);
        assert_eq!(fx.score(), 300);
    }

    #[test]
    fn a_placed_piece_settles() {
        let game = Game::new(1, 0);
        let mut fx = Fx::new(false);
        fx.handle(&Event::Placed {
            slot: 0,
            shape: 0,
            x: 3,
            y: 3,
        });
        assert!(fx.settle_scale(3, 3) > 1.0);
        assert_eq!(fx.settle_scale(4, 3), 1.0);
        run(&mut fx, &game, SETTLE_TIME + 0.02);
        assert_eq!(fx.settle_scale(3, 3), 1.0);
    }

    #[test]
    fn a_glide_ends_at_its_slot() {
        let game = Game::new(1, 0);
        let mut fx = Fx::new(false);
        fx.glide(2, vec2(100.0, 100.0));
        assert_eq!(fx.glide_to(2).unwrap().progress(), 0.0);
        run(&mut fx, &game, GLIDE_TIME + 0.02);
        assert!(fx.glide_to(2).is_none());
    }
}
