//! Scoring, as pure functions.
//!
//! - 1 point per cell placed.
//! - A line bonus for clearing `n` rows and columns at once: `10 × n(n+1)/2`, so 10, 30,
//!   60, 100… Clearing more at once is worth more than clearing the same lines one by one.
//! - A combo: the streak counts consecutive placements that cleared something, and the
//!   line bonus is multiplied by it (×1 for the first, ×2 for the next, …). A placement
//!   that clears nothing ends the streak.

pub const POINTS_PER_CELL: u32 = 1;
pub const LINE_POINTS: u32 = 10;

/// The bonus for clearing `lines` rows and columns in one placement, before the combo.
pub fn line_bonus(lines: u32) -> u32 {
    LINE_POINTS * lines * (lines + 1) / 2
}

/// What one placement scores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Award {
    /// Points for the cells placed.
    pub cells: u32,
    /// The line bonus with the combo applied.
    pub bonus: u32,
    /// The streak after this placement (0 if it cleared nothing).
    pub streak: u32,
}

impl Award {
    pub fn total(self) -> u32 {
        self.cells + self.bonus
    }
}

/// Scores a placement of `cells` cells that cleared `lines` lines, with `streak` clearing
/// placements in a row before it.
pub fn award(cells: u32, lines: u32, streak: u32) -> Award {
    let streak = if lines > 0 { streak + 1 } else { 0 };
    Award {
        cells: cells * POINTS_PER_CELL,
        bonus: line_bonus(lines) * streak,
        streak,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_bonus_grows_with_lines_at_once() {
        assert_eq!(
            (0..=5).map(line_bonus).collect::<Vec<_>>(),
            [0, 10, 30, 60, 100, 150]
        );
        // Two at once beats two one at a time.
        assert!(line_bonus(2) > 2 * line_bonus(1));
    }

    #[test]
    fn a_placement_that_clears_nothing_scores_its_cells_and_ends_the_streak() {
        assert_eq!(
            award(4, 0, 3),
            Award {
                cells: 4,
                bonus: 0,
                streak: 0
            }
        );
    }

    #[test]
    fn the_combo_multiplies_the_line_bonus() {
        let first = award(3, 1, 0);
        assert_eq!((first.streak, first.bonus, first.total()), (1, 10, 13));
        let second = award(2, 2, first.streak);
        assert_eq!((second.streak, second.bonus, second.total()), (2, 60, 62));
        let third = award(1, 1, second.streak);
        assert_eq!((third.streak, third.bonus), (3, 30));
    }
}
