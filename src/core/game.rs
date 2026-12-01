//! The rules: a tray of three pieces, placing them on the board, clearing, scoring, dealing
//! again when the tray is empty, and ending when nothing left in the tray fits.
//!
//! Now and then a dealt piece has one gilded tile (see `score.rs`). Which ones is drawn
//! from a second generator, seeded from the game's seed, so the pieces dealt are the same
//! with or without gilding. Every placement is recorded, so a game replays from its seed
//! and its moves.

use super::board::{Board, Lines, SIZE};
use super::deal::{self, Method};
use super::rng::Rng;
use super::score::{self, Award, Clear, Combo};
use super::shape::{Shape, ShapeId, SHAPES};

pub const TRAY: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Playing,
    Paused,
    /// Over, with the seconds since it ended.
    Over(f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Put the piece in tray slot `slot` with its top-left cell at `(x, y)`.
    Place {
        slot: usize,
        x: i32,
        y: i32,
    },
    TogglePause,
    Restart,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Placed {
        slot: usize,
        shape: ShapeId,
        x: i32,
        y: i32,
    },
    /// A placement that didn't fit; the piece goes back to its slot.
    Rejected {
        slot: usize,
    },
    Cleared {
        lines: Lines,
        /// The streak including this clear.
        streak: u32,
        /// The line, cross and clean-bed bonuses with the combo applied.
        bonus: u32,
        /// Whether the clear left the bed empty.
        clean: bool,
        /// The gilded cells it lifted.
        gilt: u64,
        /// The glaze of every cell by index `y * 8 + x`; the cleared ones are what was cleared.
        glazes: [u8; SIZE * SIZE],
    },
    /// The streak ran out of grace: the third placement in a row that cleared nothing.
    StreakEnded(u32),
    Dealt(Method),
    NewBest,
    GameOver,
    Paused(bool),
    Restarted,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    pub pieces: u32,
    pub lines: u32,
    /// The most lines cleared by one placement.
    pub biggest_clear: u32,
    pub best_streak: u32,
    /// Gilded tiles lifted.
    pub gilded: u32,
    /// Clears that left the bed empty.
    pub clean_beds: u32,
    /// Seconds played, not counting pauses.
    pub time: f32,
}

/// One placement, as recorded for a replay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub slot: u8,
    pub x: u8,
    pub y: u8,
}

/// The chance a dealt piece has a gilded tile: 1 in this many.
const GILD_ODDS: u64 = 8;
/// Mixed into the seed for the gilding generator, so it runs apart from the dealer's.
const GILD_SALT: u64 = 0x6117_ED7E_55E2_A7A5;

pub struct Game {
    pub board: Board,
    pub tray: [Option<ShapeId>; TRAY],
    /// Which cell of each tray piece is gilded, if one is: an index in `Shape::offsets` order.
    pub gilt: [Option<u8>; TRAY],
    pub score: u32,
    /// The best score, including this game's.
    pub best: u32,
    /// The combo streak and the misses since its last clear.
    pub combo: Combo,
    pub phase: Phase,
    pub stats: Stats,
    /// The seed this game started from: with the same placements it replays exactly.
    pub seed: u64,
    /// Every placement so far, in order.
    pub moves: Vec<Move>,
    rng: Rng,
    gild_rng: Rng,
    /// The best score before this game, to tell when it's beaten.
    best_before: u32,
    events: Vec<Event>,
}

impl Game {
    pub fn new(seed: u64, best: u32) -> Self {
        let mut g = Self {
            board: Board::new(),
            tray: [None; TRAY],
            gilt: [None; TRAY],
            score: 0,
            best,
            combo: Combo::default(),
            phase: Phase::Playing,
            stats: Stats::default(),
            seed,
            moves: Vec::new(),
            rng: Rng::new(seed),
            gild_rng: Rng::new(seed ^ GILD_SALT),
            best_before: best,
            events: Vec::new(),
        };
        g.deal();
        g
    }

    /// A fresh game, seeded from this one's generator, so a session replays from its first
    /// seed too.
    pub fn restart(&mut self) {
        let seed = self.rng.next_u64();
        *self = Self::new(seed, self.best);
        self.events.push(Event::Restarted);
    }

    pub fn is_over(&self) -> bool {
        matches!(self.phase, Phase::Over(_))
    }

    pub fn is_paused(&self) -> bool {
        self.phase == Phase::Paused
    }

    pub fn shape(&self, slot: usize) -> Option<&'static Shape> {
        self.tray
            .get(slot)
            .copied()
            .flatten()
            .map(|id| &SHAPES[id as usize])
    }

    /// Whether the piece in `slot` fits anywhere now.
    pub fn playable(&self, slot: usize) -> bool {
        self.shape(slot)
            .is_some_and(|s| self.board.fits_anywhere(s))
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    pub fn apply(&mut self, action: Action) {
        match action {
            Action::Place { slot, x, y } => {
                self.try_place(slot, x, y);
            }
            Action::TogglePause => self.toggle_pause(),
            Action::Restart => self.restart(),
        }
    }

    /// Pauses or resumes play. Does nothing once the game is over.
    pub fn toggle_pause(&mut self) {
        self.phase = match self.phase {
            Phase::Playing => Phase::Paused,
            Phase::Paused => Phase::Playing,
            Phase::Over(_) => return,
        };
        self.events.push(Event::Paused(self.is_paused()));
    }

    /// Advances the clocks.
    pub fn update(&mut self, dt: f32) {
        match &mut self.phase {
            Phase::Playing => self.stats.time += dt,
            Phase::Over(t) => *t += dt,
            Phase::Paused => {}
        }
    }

    /// Places the piece in `slot` at `(x, y)`. Returns whether it went down; if not, nothing
    /// changes but a `Rejected` event.
    pub fn try_place(&mut self, slot: usize, x: i32, y: i32) -> bool {
        let shape = match (self.phase, self.tray.get(slot).copied().flatten()) {
            (Phase::Playing, Some(id)) => id,
            _ => return false,
        };
        let s = &SHAPES[shape as usize];
        let Some((lines, gilt)) = self.board.place_gilt(s, x, y, self.gilt[slot]) else {
            self.events.push(Event::Rejected { slot });
            return false;
        };
        self.tray[slot] = None;
        self.gilt[slot] = None;
        // It fitted, so (x, y) is on the board.
        self.moves.push(Move {
            slot: slot as u8,
            x: x as u8,
            y: y as u8,
        });
        self.events.push(Event::Placed { slot, shape, x, y });

        let n = lines.count();
        let clean = self.board.bits() == 0;
        let clear = Clear {
            rows: lines.rows.count_ones(),
            cols: lines.cols.count_ones(),
            clean: n > 0 && clean,
            gilded: gilt.count_ones(),
        };
        let before = self.combo.streak;
        let award = score::award(s.cells(), clear, self.combo);
        let Award { bonus, combo, .. } = award;
        let streak = combo.streak;
        self.combo = combo;
        self.score = self.score.saturating_add(award.total());
        self.stats.pieces += 1;
        self.stats.lines += n;
        self.stats.biggest_clear = self.stats.biggest_clear.max(n);
        self.stats.best_streak = self.stats.best_streak.max(streak);
        self.stats.gilded += clear.gilded;
        self.stats.clean_beds += u32::from(clear.clean);
        if n > 0 {
            self.events.push(Event::Cleared {
                lines,
                streak,
                bonus,
                clean: clear.clean,
                gilt,
                glazes: self.board.last_glazes(),
            });
        } else if before > 0 && streak == 0 {
            self.events.push(Event::StreakEnded(before));
        }
        if self.score > self.best {
            if self.best <= self.best_before && self.best_before > 0 {
                self.events.push(Event::NewBest);
            }
            self.best = self.score;
        }

        if self.tray.iter().all(Option::is_none) {
            self.deal();
        }
        if !(0..TRAY).any(|i| self.playable(i)) {
            self.phase = Phase::Over(0.0);
            self.events.push(Event::GameOver);
        }
        true
    }

    fn deal(&mut self) {
        let d = deal::deal(&mut self.rng, self.board.bits());
        self.tray = d.shapes.map(Some);
        let gild = &mut self.gild_rng;
        self.gilt = d.shapes.map(|id| {
            let lucky = gild.below(GILD_ODDS) == 0;
            let cell = gild.below(u64::from(SHAPES[id as usize].cells())) as u8;
            lucky.then_some(cell)
        });
        self.events.push(Event::Dealt(d.method));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::board::positions;

    /// Places the piece in the first playable slot at its first spot, preferring a spot
    /// that clears.
    fn greedy(g: &mut Game) -> bool {
        for slot in 0..TRAY {
            let Some(s) = g.shape(slot) else { continue };
            let bits = g.board.bits();
            let best = positions(bits, s).max_by_key(|&(_, _, m)| Lines::of(bits | m).count());
            if let Some((x, y, _)) = best {
                return g.try_place(slot, x as i32, y as i32);
            }
        }
        false
    }

    #[test]
    fn a_game_replays_exactly_from_its_seed_and_moves() {
        let mut g = Game::new(7, 0);
        while !g.is_over() && g.moves.len() < 300 {
            assert!(greedy(&mut g));
        }
        let mut r = Game::new(g.seed, 0);
        for m in &g.moves {
            assert!(r.try_place(m.slot as usize, m.x as i32, m.y as i32));
        }
        assert_eq!(
            (r.score, r.board.clone(), r.is_over()),
            (g.score, g.board.clone(), g.is_over())
        );
    }

    #[test]
    fn some_pieces_come_gilded_without_changing_the_deals() {
        let mut gilded = 0;
        let mut dealt = 0;
        for seed in 1..200 {
            let g = Game::new(seed, 0);
            for (slot, cell) in g.gilt.iter().enumerate() {
                dealt += 1;
                if let Some(k) = cell {
                    gilded += 1;
                    assert!((*k as u32) < g.shape(slot).unwrap().cells());
                }
            }
            // The dealer's generator is untouched: the same seed deals the same pieces.
            let mut rng = Rng::new(seed);
            let d = deal::deal(&mut rng, 0);
            assert_eq!(g.tray, d.shapes.map(Some));
        }
        // About 1 in 8.
        assert!(
            (dealt / 12..dealt / 5).contains(&gilded),
            "{gilded} of {dealt}"
        );
    }

    #[test]
    fn a_gilded_tile_doubles_its_clear() {
        let mut g = Game::new(1, 0);
        let mono = SHAPES.iter().position(|s| s.name == "mono").unwrap() as ShapeId;
        g.board = Board::from_bits(1 << 32 | 0x7F);
        g.tray = [Some(mono), Some(mono), Some(mono)];
        g.gilt = [Some(0), None, None];
        g.take_events();
        assert!(g.try_place(0, 7, 0));
        assert_eq!(g.score, 10 + 100 * 2);
        assert_eq!((g.stats.gilded, g.board.gilt()), (1, 0));
        assert!(g
            .take_events()
            .iter()
            .any(|e| matches!(e, Event::Cleared { gilt, bonus: 200, .. } if *gilt == 1 << 7)));
    }

    #[test]
    fn a_new_game_deals_three() {
        let g = Game::new(1, 0);
        assert!(g.tray.iter().all(Option::is_some));
        assert_eq!(g.phase, Phase::Playing);
    }

    #[test]
    fn placing_scores_cells_and_empties_the_slot() {
        let mut g = Game::new(1, 0);
        let s = g.shape(0).unwrap();
        g.take_events();
        assert!(g.try_place(0, 0, 0));
        assert_eq!(g.tray[0], None);
        assert_eq!(g.score, s.cells() * score::POINTS_PER_CELL);
        assert_eq!(g.stats.pieces, 1);
        assert!(matches!(
            g.take_events()[0],
            Event::Placed {
                slot: 0,
                x: 0,
                y: 0,
                ..
            }
        ));
    }

    #[test]
    fn a_piece_that_does_not_fit_goes_back() {
        let mut g = Game::new(1, 0);
        g.try_place(0, 0, 0);
        g.take_events();
        // Off the board, then on top of the first piece.
        assert!(!g.try_place(1, -1, 0));
        assert!(!g.try_place(1, 0, 0));
        assert!(!g.try_place(1, SIZE as i32, 0));
        assert!(g.tray[1].is_some());
        assert_eq!(g.take_events(), [Event::Rejected { slot: 1 }; 3]);
        // An empty slot does nothing at all.
        assert!(!g.try_place(0, 4, 4));
        assert!(g.take_events().is_empty());
    }

    #[test]
    fn the_tray_is_dealt_again_when_empty() {
        let mut g = Game::new(3, 0);
        for _ in 0..3 {
            assert!(greedy(&mut g));
        }
        assert!(g.tray.iter().all(Option::is_some));
        assert_eq!(
            g.take_events()
                .iter()
                .filter(|e| matches!(e, Event::Dealt(_)))
                .count(),
            2
        );
    }

    #[test]
    fn clears_score_with_the_streak_and_the_third_miss_ends_it() {
        let mut g = Game::new(1, 0);
        // Rows 0 and 1 full but for the last cell, which two monos will fill, and one tile
        // in row 4 so the bed isn't left clean.
        let mono = SHAPES.iter().position(|s| s.name == "mono").unwrap() as ShapeId;
        let i3 = SHAPES.iter().position(|s| s.name == "I3 h").unwrap() as ShapeId;
        g.board = Board::from_bits(1 << 32 | 0x7F7F);
        g.tray = [Some(mono), Some(mono), Some(i3)];
        g.gilt = [None; TRAY];
        g.take_events();

        assert!(g.try_place(0, 7, 0));
        assert_eq!((g.combo.streak, g.score), (1, 10 + 100));
        assert!(g.try_place(1, 7, 1));
        assert_eq!((g.combo.streak, g.score), (2, 110 + 10 + 300));
        let events = g.take_events();
        assert!(events.iter().any(|e| matches!(
            e,
            Event::Cleared {
                lines: Lines {
                    rows: 0b10,
                    cols: 0
                },
                streak: 2,
                bonus: 300,
                clean: false,
                ..
            }
        )));

        // A miss leaves the streak going, with one miss of grace left.
        assert!(g.try_place(2, 0, 5));
        assert_eq!(
            (g.combo.streak, g.combo.grace_left(), g.score),
            (2, 1, 420 + 30)
        );
        g.tray = [Some(mono), Some(mono), Some(mono)];
        g.gilt = [None; TRAY];
        assert!(g.try_place(0, 0, 7));
        assert_eq!((g.combo.streak, g.combo.grace_left()), (2, 0));
        assert!(!g
            .take_events()
            .iter()
            .any(|e| matches!(e, Event::StreakEnded(_))));
        assert!(g.try_place(1, 2, 7));
        assert_eq!(g.combo.streak, 0);
        assert_eq!(g.stats.best_streak, 2);
        assert_eq!(g.stats.lines, 2);
        assert!(g.take_events().contains(&Event::StreakEnded(2)));
    }

    #[test]
    fn a_clear_that_empties_the_bed_earns_the_clean_bonus() {
        let mut g = Game::new(1, 0);
        let mono = SHAPES.iter().position(|s| s.name == "mono").unwrap() as ShapeId;
        g.board = Board::from_bits(0x7F);
        g.tray = [Some(mono), Some(mono), Some(mono)];
        g.gilt = [None; TRAY];
        g.take_events();
        assert!(g.try_place(0, 7, 0));
        assert_eq!(g.score, 10 + 100 + 3000);
        assert!(g.take_events().iter().any(|e| matches!(
            e,
            Event::Cleared {
                clean: true,
                bonus: 3100,
                ..
            }
        )));
    }

    #[test]
    fn it_ends_when_nothing_left_fits() {
        let mut g = Game::new(1, 0);
        let mono = SHAPES.iter().position(|s| s.name == "mono").unwrap() as ShapeId;
        let big = SHAPES.iter().position(|s| s.name == "square 3").unwrap() as ShapeId;
        // A checkerboard: monos fit, nothing bigger does, and no mono completes a line.
        g.board = Board::from_bits(0xAA55_AA55_AA55_AA55);
        g.tray = [Some(mono), Some(big), None];
        g.gilt = [None; TRAY];
        assert!(g.try_place(0, 1, 0));
        assert!(g.is_over());
        assert_eq!(g.take_events().last(), Some(&Event::GameOver));
        // Nothing more happens until a restart.
        assert!(!g.try_place(1, 0, 0));
        g.update(0.5);
        assert_eq!(g.phase, Phase::Over(0.5));
    }

    #[test]
    fn a_whole_game_replays_from_its_seed() {
        let play = |seed| {
            let mut g = Game::new(seed, 0);
            let mut trays = Vec::new();
            while !g.is_over() && g.stats.pieces < 500 {
                trays.push(g.tray);
                assert!(greedy(&mut g));
            }
            (trays, g.score)
        };
        assert_eq!(play(11), play(11));
        assert_ne!(play(11).0, play(12).0);
    }

    #[test]
    fn pausing_stops_play_and_the_clock() {
        let mut g = Game::new(1, 0);
        g.apply(Action::TogglePause);
        assert!(g.is_paused());
        g.update(1.0);
        assert!(!g.try_place(0, 0, 0));
        g.apply(Action::TogglePause);
        g.update(1.0);
        assert_eq!(g.stats.time, 1.0);
        assert!(g.try_place(0, 0, 0));
    }

    #[test]
    fn the_best_score_follows_and_restart_keeps_it() {
        let mut g = Game::new(1, 5);
        let mut announced = false;
        while !g.is_over() && g.stats.pieces < 200 {
            greedy(&mut g);
            announced |= g.take_events().contains(&Event::NewBest);
        }
        assert!(g.best >= g.score && g.best >= 5);
        assert!(announced);
        let best = g.best;
        let seed = g.seed;
        g.apply(Action::Restart);
        assert_eq!((g.score, g.best, g.phase), (0, best, Phase::Playing));
        assert_ne!(g.seed, seed);
        assert!(matches!(
            g.take_events()[..],
            [Event::Dealt(_), Event::Restarted]
        ));
    }
}
