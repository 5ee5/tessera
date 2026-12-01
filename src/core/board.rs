//! The 8×8 mortar bed. Occupancy is a bitboard (bit `y * 8 + x`), so fitting, placing and
//! finding full lines are a few integer operations, and the dealer's search stays cheap.
//! Each filled cell also remembers its glaze, for drawing, and whether it's gilded: a gold
//! tile that multiplies the bonus of the clear that lifts it.

use super::shape::Shape;

pub const SIZE: usize = 8;

/// Bit masks for each row and column.
const fn row_mask(y: usize) -> u64 {
    0xFF << (y * SIZE)
}

const fn col_mask(x: usize) -> u64 {
    0x0101_0101_0101_0101 << x
}

/// Which rows and columns are full, one bit each (bit `i` = row or column `i`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lines {
    pub rows: u8,
    pub cols: u8,
}

impl Lines {
    pub fn of(bits: u64) -> Self {
        let mut lines = Lines::default();
        for i in 0..SIZE {
            if bits & row_mask(i) == row_mask(i) {
                lines.rows |= 1 << i;
            }
            if bits & col_mask(i) == col_mask(i) {
                lines.cols |= 1 << i;
            }
        }
        lines
    }

    pub fn count(self) -> u32 {
        self.rows.count_ones() + self.cols.count_ones()
    }

    /// Every cell in these lines.
    pub fn mask(self) -> u64 {
        (0..SIZE).fold(0, |m, i| {
            let r = if self.rows >> i & 1 == 1 {
                row_mask(i)
            } else {
                0
            };
            let c = if self.cols >> i & 1 == 1 {
                col_mask(i)
            } else {
                0
            };
            m | r | c
        })
    }

    #[cfg(test)]
    pub fn row_indices(self) -> impl Iterator<Item = u8> {
        (0..SIZE as u8).filter(move |i| self.rows >> i & 1 == 1)
    }

    #[cfg(test)]
    pub fn col_indices(self) -> impl Iterator<Item = u8> {
        (0..SIZE as u8).filter(move |i| self.cols >> i & 1 == 1)
    }
}

/// Places `mask` on `bits` (which must not overlap it) and clears every full row and column
/// at once. Returns the new occupancy and the lines cleared.
pub fn place_bits(bits: u64, mask: u64) -> (u64, Lines) {
    let filled = bits | mask;
    let lines = Lines::of(filled);
    (filled & !lines.mask(), lines)
}

/// Whether `shape` fits somewhere on `bits`.
pub fn fits_anywhere(bits: u64, shape: &Shape) -> bool {
    positions(bits, shape).next().is_some()
}

/// Every position `shape` fits at on `bits`, as `(x, y, mask)`.
pub fn positions(bits: u64, shape: &Shape) -> impl Iterator<Item = (u8, u8, u64)> + '_ {
    let w = SIZE as u8 + 1 - shape.width;
    let h = SIZE as u8 + 1 - shape.height;
    (0..h)
        .flat_map(move |y| (0..w).map(move |x| (x, y)))
        .filter_map(move |(x, y)| {
            let m = shape.at(x, y)?;
            (m & bits == 0).then_some((x, y, m))
        })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    bits: u64,
    /// The glaze of each filled cell, by index `y * 8 + x`.
    glaze: [u8; SIZE * SIZE],
    /// The gilded cells, a subset of `bits`.
    gilt: u64,
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

impl Board {
    pub fn new() -> Self {
        Self {
            bits: 0,
            glaze: [0; SIZE * SIZE],
            gilt: 0,
        }
    }

    pub fn bits(&self) -> u64 {
        self.bits
    }

    /// The gilded cells.
    pub fn gilt(&self) -> u64 {
        self.gilt
    }

    pub fn gilded(&self, x: usize, y: usize) -> bool {
        self.gilt >> (y * SIZE + x) & 1 == 1
    }

    pub fn filled(&self, x: usize, y: usize) -> bool {
        self.bits >> (y * SIZE + x) & 1 == 1
    }

    /// The glaze at a filled cell, or `None` if it's empty.
    pub fn glaze(&self, x: usize, y: usize) -> Option<u8> {
        self.filled(x, y).then(|| self.glaze[y * SIZE + x])
    }

    /// The glaze every cell was last laid in, filled or not, by index `y * 8 + x`. Right after
    /// a clear, the cleared cells still hold theirs, so they can be drawn lifting off.
    pub fn last_glazes(&self) -> [u8; SIZE * SIZE] {
        self.glaze
    }

    /// The cells `shape` would cover at `(x, y)`, if it fits there. `x` and `y` may be off
    /// the board (negative or too big), which never fits.
    pub fn fit(&self, shape: &Shape, x: i32, y: i32) -> Option<u64> {
        let (x, y) = (u8::try_from(x).ok()?, u8::try_from(y).ok()?);
        shape.at(x, y).filter(|m| m & self.bits == 0)
    }

    pub fn fits_anywhere(&self, shape: &Shape) -> bool {
        fits_anywhere(self.bits, shape)
    }

    /// The lines placing `shape` at `(x, y)` would clear, if it fits there.
    pub fn would_clear(&self, shape: &Shape, x: i32, y: i32) -> Option<Lines> {
        self.fit(shape, x, y).map(|m| Lines::of(self.bits | m))
    }

    /// Places `shape` at `(x, y)` and clears full lines. Returns the lines cleared, or `None`
    /// (leaving the board unchanged) if it doesn't fit.
    #[cfg(test)]
    pub fn place(&mut self, shape: &Shape, x: i32, y: i32) -> Option<Lines> {
        self.place_gilt(shape, x, y, None).map(|(lines, _)| lines)
    }

    /// As [`place`](Self::place), with the shape's `gilt`th cell (in [`Shape::offsets`]
    /// order) gilded. Also returns the gilded cells the clear lifted.
    pub fn place_gilt(
        &mut self,
        shape: &Shape,
        x: i32,
        y: i32,
        gilt: Option<u8>,
    ) -> Option<(Lines, u64)> {
        let m = self.fit(shape, x, y)?;
        for (i, g) in self.glaze.iter_mut().enumerate() {
            if m >> i & 1 == 1 {
                *g = shape.glaze;
            }
        }
        if let Some((dx, dy)) = gilt.and_then(|k| shape.offsets().nth(k as usize)) {
            self.gilt |= 1 << ((y as usize + dy as usize) * SIZE + x as usize + dx as usize);
        }
        let (bits, lines) = place_bits(self.bits, m);
        self.bits = bits;
        let lifted = self.gilt & lines.mask();
        self.gilt &= !lifted;
        Some((lines, lifted))
    }

    /// Builds a board from rows of `#` and `.`, for tests. Filled cells get glaze 0.
    #[cfg(test)]
    pub fn from_rows(rows: [&str; SIZE]) -> Self {
        let mut b = Board::new();
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.bytes().enumerate() {
                if c == b'#' {
                    b.bits |= 1 << (y * SIZE + x);
                }
            }
        }
        b
    }

    #[cfg(test)]
    pub fn from_bits(bits: u64) -> Self {
        Board {
            bits,
            glaze: [0; SIZE * SIZE],
            gilt: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::shape::SHAPES;

    fn named(name: &str) -> &'static Shape {
        SHAPES.iter().find(|s| s.name == name).unwrap()
    }

    #[test]
    fn a_shape_fits_only_on_empty_cells_inside_the_board() {
        let b = Board::from_rows([
            "#.......", "........", "........", "........", "........", "........", "........",
            "........",
        ]);
        let sq = named("square 2");
        assert!(b.fit(sq, 0, 0).is_none());
        assert!(b.fit(sq, 1, 0).is_some());
        assert!(b.fit(sq, 6, 6).is_some());
        assert!(b.fit(sq, 7, 6).is_none());
        assert!(b.fit(sq, -1, 3).is_none());
        assert!(b.fit(sq, 3, 8).is_none());
    }

    #[test]
    fn a_full_row_and_column_clear_together() {
        // Row 7 and column 0 each miss only the corner (0, 7).
        let mut b = Board::from_rows([
            "#.......", "#.......", "#.......", "#.......", "#.......", "#.......", "#.......",
            ".#######",
        ]);
        b.glaze[7 * SIZE + 7] = 3;
        let lines = b.place(named("mono"), 0, 7).unwrap();
        assert_eq!(
            lines,
            Lines {
                rows: 1 << 7,
                cols: 1
            }
        );
        assert_eq!(lines.count(), 2);
        assert_eq!(b.bits(), 0);
        assert_eq!(b.glaze(7, 7), None);
    }

    #[test]
    fn several_rows_clear_at_once_and_others_stay() {
        let mut b = Board::from_rows([
            "######..", "######..", "#.......", "........", "........", "........", "........",
            "........",
        ]);
        let lines = b.place(named("square 2"), 6, 0).unwrap();
        assert_eq!(
            lines,
            Lines {
                rows: 0b11,
                cols: 0
            }
        );
        assert!(b.filled(0, 2));
        assert_eq!(b.bits().count_ones(), 1);
    }

    #[test]
    fn a_failed_place_changes_nothing() {
        let mut b = Board::from_rows([
            "#.......", "........", "........", "........", "........", "........", "........",
            "........",
        ]);
        let before = b.clone();
        assert_eq!(b.place(named("I3 h"), 0, 0), None);
        assert_eq!(b, before);
    }

    #[test]
    fn placed_cells_keep_their_glaze() {
        let mut b = Board::new();
        let s = named("T up");
        b.place(s, 2, 3).unwrap();
        assert_eq!(b.glaze(3, 3), Some(s.glaze));
        assert_eq!(b.glaze(2, 3), None);
        assert_eq!(b.glaze(2, 4), Some(s.glaze));
    }

    #[test]
    fn would_clear_previews_without_placing() {
        let b = Board::from_rows([
            "#######.", "........", "........", "........", "........", "........", "........",
            "........",
        ]);
        assert_eq!(
            b.would_clear(named("mono"), 7, 0),
            Some(Lines { rows: 1, cols: 0 })
        );
        assert!(b.bits().count_ones() == 7);
    }

    #[test]
    fn fits_anywhere_finds_the_last_hole() {
        let mut bits = u64::MAX;
        bits &= !(1 << 36 | 1 << 37);
        assert!(fits_anywhere(bits, named("domino h")));
        assert!(!fits_anywhere(bits, named("domino v")));
        assert!(fits_anywhere(bits, named("mono")));
        assert_eq!(positions(bits, named("mono")).count(), 2);
        assert!(Board::from_bits(bits).fits_anywhere(named("mono")));
    }

    #[test]
    fn line_masks() {
        assert_eq!(Lines { rows: 1, cols: 0 }.mask(), 0xFF);
        assert_eq!(Lines { rows: 0, cols: 1 }.mask(), 0x0101_0101_0101_0101);
        let both = Lines {
            rows: 0b10,
            cols: 0b100,
        };
        assert_eq!(both.mask().count_ones(), 15);
        assert_eq!(both.row_indices().collect::<Vec<_>>(), [1]);
        assert_eq!(both.col_indices().collect::<Vec<_>>(), [2]);
    }

    #[test]
    fn a_gilded_cell_stays_until_its_line_clears() {
        // A gilded mono completing row 0 is lifted with it.
        let mut b = Board::from_bits(0x7F);
        let (lines, lifted) = b.place_gilt(named("mono"), 7, 0, Some(0)).unwrap();
        assert_eq!((lines.count(), lifted, b.gilt()), (1, 1 << 7, 0));
        // An I3 with its third cell gilded: (3, 4) is gold until row 4 clears.
        let (lines, lifted) = b.place_gilt(named("I3 v"), 3, 2, Some(2)).unwrap();
        assert_eq!((lines.count(), lifted), (0, 0));
        assert!(b.gilded(3, 4) && !b.gilded(3, 2));
        b.place(named("I3 h"), 0, 4).unwrap();
        assert!(b.gilded(3, 4));
        let (lines, lifted) = b.place_gilt(named("I4 h"), 4, 4, None).unwrap();
        assert_eq!(lines.rows, 1 << 4);
        assert_eq!(lifted, 1 << (4 * SIZE + 3));
        assert!(!b.gilded(3, 4));
    }
}
