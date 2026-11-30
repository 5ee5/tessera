//! The fixed set of shapes. There is no rotation, so every orientation is its own shape.
//!
//! A shape is a bitmask anchored at its top-left corner, using the board's layout (bit
//! `y * 8 + x`), so placing it at `(x, y)` is a shift by `y * 8 + x`.

use super::board::SIZE;

/// An index into [`SHAPES`].
pub type ShapeId = u8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub name: &'static str,
    /// Cells at the origin, bit `y * 8 + x`.
    pub mask: u64,
    pub width: u8,
    pub height: u8,
    /// How often it's drawn, relative to the others.
    pub weight: u32,
    /// Which glaze it's laid in (an index into the renderer's palette).
    pub glaze: u8,
}

impl Shape {
    pub const fn cells(&self) -> u32 {
        self.mask.count_ones()
    }

    /// The mask moved to `(x, y)`, or `None` if it would stick out of the board.
    pub const fn at(&self, x: u8, y: u8) -> Option<u64> {
        if x as usize + self.width as usize > SIZE || y as usize + self.height as usize > SIZE {
            None
        } else {
            Some(self.mask << (y as usize * SIZE + x as usize))
        }
    }

    /// Each cell's `(x, y)` relative to the shape's top-left.
    pub fn offsets(&self) -> impl Iterator<Item = (u8, u8)> + '_ {
        (0..SIZE as u8 * SIZE as u8)
            .filter(|i| self.mask >> i & 1 == 1)
            .map(|i| (i % SIZE as u8, i / SIZE as u8))
    }
}

/// Builds a shape from rows of `#` (filled) and `.` (empty).
const fn shape(name: &'static str, rows: &[&str], weight: u32, glaze: u8) -> Shape {
    let mut mask = 0u64;
    let mut width = 0;
    let mut y = 0;
    while y < rows.len() {
        let row = rows[y].as_bytes();
        let mut x = 0;
        while x < row.len() {
            if row[x] == b'#' {
                mask |= 1 << (y * SIZE + x);
                if x + 1 > width {
                    width = x + 1;
                }
            }
            x += 1;
        }
        y += 1;
    }
    Shape {
        name,
        mask,
        width: width as u8,
        height: rows.len() as u8,
        weight,
        glaze,
    }
}

// Glazes, by family, so a family always reads as the same tile.
const TERRACOTTA: u8 = 0;
const SAGE: u8 = 1;
const TEAL: u8 = 2;
const OCHRE: u8 = 3;
const LAVENDER: u8 = 4;
const SLATE: u8 = 5;
const ROSE: u8 = 6;

/// Number of glazes the shapes use.
pub const GLAZES: usize = 7;

#[rustfmt::skip]
pub const SHAPES: [Shape; 37] = [
    shape("mono", &["#"], 4, ROSE),
    shape("domino h", &["##"], 6, ROSE),
    shape("domino v", &["#", "#"], 6, ROSE),
    shape("I3 h", &["###"], 5, OCHRE),
    shape("I3 v", &["#", "#", "#"], 5, OCHRE),
    shape("I4 h", &["####"], 4, TEAL),
    shape("I4 v", &["#", "#", "#", "#"], 4, TEAL),
    shape("I5 h", &["#####"], 2, SLATE),
    shape("I5 v", &["#", "#", "#", "#", "#"], 2, SLATE),
    shape("square 2", &["##", "##"], 6, TERRACOTTA),
    shape("square 3", &["###", "###", "###"], 2, TERRACOTTA),
    shape("corner 2 ┘", &["##", "#."], 4, SAGE),
    shape("corner 2 └", &["##", ".#"], 4, SAGE),
    shape("corner 2 ┐", &["#.", "##"], 4, SAGE),
    shape("corner 2 ┌", &[".#", "##"], 4, SAGE),
    shape("corner 3 ┌", &["###", "#..", "#.."], 2, SLATE),
    shape("corner 3 ┐", &["###", "..#", "..#"], 2, SLATE),
    shape("corner 3 └", &["#..", "#..", "###"], 2, SLATE),
    shape("corner 3 ┘", &["..#", "..#", "###"], 2, SLATE),
    shape("L up", &["#.", "#.", "##"], 2, LAVENDER),
    shape("L right", &["###", "#.."], 2, LAVENDER),
    shape("L down", &["##", ".#", ".#"], 2, LAVENDER),
    shape("L left", &["..#", "###"], 2, LAVENDER),
    shape("J up", &[".#", ".#", "##"], 2, LAVENDER),
    shape("J right", &["#..", "###"], 2, LAVENDER),
    shape("J down", &["##", "#.", "#."], 2, LAVENDER),
    shape("J left", &["###", "..#"], 2, LAVENDER),
    shape("T up", &[".#.", "###"], 3, TEAL),
    shape("T down", &["###", ".#."], 3, TEAL),
    shape("T left", &[".#", "##", ".#"], 3, TEAL),
    shape("T right", &["#.", "##", "#."], 3, TEAL),
    shape("S h", &[".##", "##."], 3, OCHRE),
    shape("S v", &["#.", "##", ".#"], 3, OCHRE),
    shape("Z h", &["##.", ".##"], 3, OCHRE),
    shape("Z v", &[".#", "##", "#."], 3, OCHRE),
    shape("bar 2×3 h", &["###", "###"], 2, TERRACOTTA),
    shape("bar 2×3 v", &["##", "##", "##"], 2, TERRACOTTA),
];

/// The sum of every shape's weight.
pub fn total_weight() -> u32 {
    SHAPES.iter().map(|s| s.weight).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_shape_is_well_formed() {
        for s in &SHAPES {
            assert!(s.mask != 0, "{} is empty", s.name);
            assert!(s.weight > 0, "{} is never dealt", s.name);
            assert!((s.glaze as usize) < GLAZES, "{} has no glaze", s.name);
            // The bounding box is tight: something in the first row, first column, last row
            // and last column.
            let cells: Vec<_> = s.offsets().collect();
            assert!(cells.iter().any(|&(_, y)| y == 0), "{}", s.name);
            assert!(cells.iter().any(|&(x, _)| x == 0), "{}", s.name);
            assert!(cells.iter().any(|&(_, y)| y == s.height - 1), "{}", s.name);
            assert!(cells.iter().any(|&(x, _)| x == s.width - 1), "{}", s.name);
        }
    }

    #[test]
    fn no_two_shapes_are_the_same() {
        let masks: HashSet<u64> = SHAPES.iter().map(|s| s.mask).collect();
        assert_eq!(masks.len(), SHAPES.len());
    }

    #[test]
    fn shapes_are_connected() {
        for s in &SHAPES {
            let cells: Vec<_> = s.offsets().collect();
            let mut seen = vec![cells[0]];
            let mut i = 0;
            while i < seen.len() {
                let (x, y) = seen[i];
                for &c in &cells {
                    let near = x.abs_diff(c.0) + y.abs_diff(c.1) == 1;
                    if near && !seen.contains(&c) {
                        seen.push(c);
                    }
                }
                i += 1;
            }
            assert_eq!(seen.len(), cells.len(), "{} is in pieces", s.name);
        }
    }

    #[test]
    fn placing_shifts_and_stays_on_the_board() {
        let corner = SHAPES.iter().find(|s| s.name == "corner 2 ┘").unwrap();
        assert_eq!(corner.cells(), 3);
        assert_eq!(corner.at(1, 2), Some(corner.mask << 17));
        assert_eq!(corner.at(6, 6), Some(corner.mask << 54));
        assert_eq!(corner.at(7, 0), None);
        assert_eq!(corner.at(0, 7), None);
    }
}
