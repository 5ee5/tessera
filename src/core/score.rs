//! Scoring, as pure functions.
//!
//! - 10 points per cell placed.
//! - A line bonus for clearing `n` rows and columns at once: `100 × n(n+1)/2`, so 100,
//!   300, 600, 1000… Clearing more at once is worth more than clearing the same lines one
//!   by one.
//! - A cross bonus of 200 for every place a cleared row crosses a cleared column: lines
//!   that run both ways are harder to set up than lines that run one way.
//! - A clean-bed bonus of 3000 when a clear leaves the bed empty.
//! - Gilded tiles: each one a clear lifts adds the bonus again, so one doubles it.
//!
//! Every value is ten times what the rules need, for scores with some heft to them.
//! - A combo: the streak counts clearing placements, and the bonuses above are multiplied
//!   by `n(n+1)/2` for a streak of `n`: ×1, ×3, ×6, ×10, ×15… with no cap, so a long
//!   streak is a jackpot. The streak forgives: it survives two placements in a row that
//!   clear nothing and ends on the third.

pub const POINTS_PER_CELL: u32 = 10;
pub const LINE_POINTS: u32 = 100;
pub const CROSS_POINTS: u32 = 200;
pub const CLEAN_POINTS: u32 = 3000;
/// Placements in a row that may clear nothing without ending the streak.
pub const GRACE: u32 = 2;

/// The bonus for clearing `lines` rows and columns in one placement, before the combo.
pub fn line_bonus(lines: u32) -> u32 {
    LINE_POINTS * lines * (lines + 1) / 2
}

/// The combo multiplier for a streak: the `streak`th triangular number.
pub fn multiplier(streak: u32) -> u32 {
    streak.saturating_mul(streak.saturating_add(1)) / 2
}

/// What one placement cleared.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clear {
    pub rows: u32,
    pub cols: u32,
    /// Whether the bed is empty after it.
    pub clean: bool,
    /// Gilded tiles it lifted.
    pub gilded: u32,
}

impl Clear {
    pub fn lines(self) -> u32 {
        self.rows + self.cols
    }

    /// Where cleared rows cross cleared columns.
    pub fn crossings(self) -> u32 {
        self.rows * self.cols
    }
}

/// The combo state between placements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Combo {
    /// Clearing placements since the streak began (0 if there is none).
    pub streak: u32,
    /// Placements in a row since the last clear, while a streak is going.
    pub misses: u32,
}

impl Combo {
    /// Misses left before the streak ends.
    pub fn grace_left(self) -> u32 {
        GRACE - self.misses.min(GRACE)
    }
}

/// What one placement scores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Award {
    /// Points for the cells placed.
    pub cells: u32,
    /// The line, cross and clean-bed bonuses with the combo applied.
    pub bonus: u32,
    /// The combo after this placement.
    pub combo: Combo,
}

impl Award {
    pub fn total(self) -> u32 {
        self.cells + self.bonus
    }
}

/// Scores a placement of `cells` cells that cleared `clear`, with the combo `combo` before it.
pub fn award(cells: u32, clear: Clear, combo: Combo) -> Award {
    let cells = cells.saturating_mul(POINTS_PER_CELL);
    if clear.lines() == 0 {
        let combo = if combo.streak > 0 && combo.misses < GRACE {
            Combo {
                streak: combo.streak,
                misses: combo.misses + 1,
            }
        } else {
            Combo::default()
        };
        return Award {
            cells,
            bonus: 0,
            combo,
        };
    }
    let streak = combo.streak + 1;
    let base = line_bonus(clear.lines())
        + CROSS_POINTS * clear.crossings()
        + if clear.clean { CLEAN_POINTS } else { 0 };
    Award {
        cells,
        bonus: base
            .saturating_mul(multiplier(streak))
            .saturating_mul(1 + clear.gilded),
        combo: Combo { streak, misses: 0 },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(n: u32) -> Clear {
        Clear {
            rows: n,
            ..Clear::default()
        }
    }

    fn streak(n: u32) -> Combo {
        Combo {
            streak: n,
            misses: 0,
        }
    }

    #[test]
    fn the_line_bonus_grows_with_lines_at_once() {
        assert_eq!(
            (0..=5).map(line_bonus).collect::<Vec<_>>(),
            [0, 100, 300, 600, 1000, 1500]
        );
        // Two at once beats two one at a time.
        assert!(line_bonus(2) > 2 * line_bonus(1));
    }

    #[test]
    fn a_placement_that_clears_nothing_scores_its_cells_and_starts_no_streak() {
        let a = award(4, Clear::default(), Combo::default());
        assert_eq!((a.cells, a.bonus, a.combo), (40, 0, Combo::default()));
    }

    #[test]
    fn the_combo_multiplies_the_bonus() {
        let first = award(3, rows(1), Combo::default());
        assert_eq!(
            (first.combo.streak, first.bonus, first.total()),
            (1, 100, 130)
        );
        let second = award(2, rows(2), first.combo);
        assert_eq!(
            (second.combo.streak, second.bonus, second.total()),
            (2, 900, 920)
        );
        let third = award(1, rows(1), second.combo);
        assert_eq!((third.combo.streak, third.bonus), (3, 600));
    }

    #[test]
    fn the_streak_survives_two_misses_and_ends_on_the_third() {
        let mut c = streak(3);
        for left in [1, 0] {
            c = award(2, Clear::default(), c).combo;
            assert_eq!((c.streak, c.grace_left()), (3, left));
        }
        // A clear restores the grace and keeps counting.
        let back = award(1, rows(1), c);
        assert_eq!((back.combo, back.bonus), (streak(4), 1000));
        // Three misses in a row end it.
        for _ in 0..3 {
            c = award(2, Clear::default(), c).combo;
        }
        assert_eq!(c, Combo::default());
    }

    #[test]
    fn the_multiplier_climbs_without_a_cap() {
        assert_eq!(
            (1..=6).map(multiplier).collect::<Vec<_>>(),
            [1, 3, 6, 10, 15, 21]
        );
        assert_eq!(award(1, rows(1), streak(19)).bonus, 21000);
        // A streak that could never happen still doesn't overflow.
        assert_eq!(multiplier(u32::MAX), u32::MAX / 2);
        assert_eq!(award(1, rows(1), streak(1 << 20)).bonus, u32::MAX);
    }

    #[test]
    fn crossing_lines_and_a_clean_bed_add_to_the_bonus() {
        let cross = Clear {
            rows: 2,
            cols: 1,
            ..Clear::default()
        };
        // Three lines (600) and two crossings (400).
        assert_eq!(award(5, cross, Combo::default()).bonus, 1000);
        let clean = Clear {
            rows: 1,
            clean: true,
            ..Clear::default()
        };
        assert_eq!(award(5, clean, Combo::default()).bonus, 3100);
        assert_eq!(award(5, clean, streak(1)).bonus, 9300);
    }

    #[test]
    fn each_gilded_tile_adds_the_bonus_again() {
        let gilt = |n| Clear {
            rows: 1,
            gilded: n,
            ..Clear::default()
        };
        assert_eq!(award(1, gilt(0), streak(1)).bonus, 300);
        assert_eq!(award(1, gilt(1), streak(1)).bonus, 600);
        assert_eq!(award(1, gilt(2), streak(1)).bonus, 900);
        // Cells still score as cells.
        assert_eq!(award(1, gilt(1), streak(1)).cells, 10);
    }
}
