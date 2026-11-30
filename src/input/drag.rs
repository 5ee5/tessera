//! Dragging a piece from the tray to the board. Pure: pointer positions and the layout go
//! in, and where the piece is drawn and where it would land come out, so it's tested
//! without a window. The mouse and touch both drive it, through `mod.rs`.
//!
//! A picked-up piece grows from tray size to board size. With the mouse it stays under the
//! cursor where it was grabbed. With a finger it is lifted: drawn `lift` pixels above the
//! fingertip, with the finger at the middle of its bottom edge, so the finger never hides it,
//! and it moves [`TOUCH_GAIN`] times as far as the finger, so a short drag up from the tray
//! reaches the top of the board.
//! Where it lands is worked out from where it's drawn, not from the finger.

use macroquad::math::{vec2, Vec2};

use crate::core::{Board, Shape, TRAY};
use crate::layout::Layout;

/// How far, in cells, the drawn piece may be from a board position and still snap to it.
/// Above 0.5, so a piece just off a blocked spot finds the free one next to it.
pub const SNAP: f32 = 0.7;

/// How much further than the finger a piece carried by touch moves.
pub const TOUCH_GAIN: f32 = 1.35;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub slot: usize,
    /// From the piece's top-left to the pointer, in screen pixels at board size, before
    /// lifting.
    pub grab: Vec2,
    pub pointer: Vec2,
    /// Where the pointer picked the piece up.
    pub start: Vec2,
    /// How far above the pointer the piece is drawn.
    pub lift: f32,
    /// How much further than the pointer the piece moves: 1 for the mouse.
    pub gain: f32,
}

impl Held {
    /// The top-left of the dragged piece, on screen, at board size.
    pub fn origin(&self) -> Vec2 {
        let pointer = self.start + (self.pointer - self.start) * self.gain;
        pointer - self.grab - vec2(0.0, self.lift)
    }
}

/// Picks up the piece in the tray slot under `at`, if there is one.
pub fn pick(layout: &Layout, tray: [Option<&Shape>; TRAY], at: Vec2, lift: f32) -> Option<Held> {
    let slot = layout.slots.iter().position(|r| r.contains(at))?;
    let shape = tray[slot]?;
    let size = vec2(shape.width as f32, shape.height as f32);
    let grab = if lift > 0.0 {
        // The finger at the middle of the bottom edge.
        vec2(size.x / 2.0, size.y) * layout.cell
    } else {
        // The same spot of the piece stays under the cursor as it grows.
        let o = layout.tray_origin(slot, shape.width, shape.height);
        let rel = ((at - o) / layout.tray_cell).clamp(Vec2::ZERO, size);
        rel * layout.cell
    };
    Some(Held {
        slot,
        grab,
        pointer: at,
        start: at,
        lift,
        gain: if lift > 0.0 { TOUCH_GAIN } else { 1.0 },
    })
}

/// Where a piece drawn with its top-left at `origin` would go on the board, as a cell, if it
/// fits there or close by.
pub fn snap(layout: &Layout, board: &Board, shape: &Shape, origin: Vec2) -> Option<(i32, i32)> {
    let f = (origin - layout.board.point()) / layout.cell;
    let (rx, ry) = (f.x.round() as i32, f.y.round() as i32);
    let mut best: Option<((i32, i32), f32)> = None;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (x, y) = (rx + dx, ry + dy);
            let d = f.distance(vec2(x as f32, y as f32));
            if d > SNAP || board.fit(shape, x, y).is_none() {
                continue;
            }
            if best.is_none_or(|(_, bd)| d < bd) {
                best = Some(((x, y), d));
            }
        }
    }
    best.map(|(c, _)| c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::shape::SHAPES;

    fn named(name: &str) -> &'static Shape {
        SHAPES.iter().find(|s| s.name == name).unwrap()
    }

    fn layout() -> Layout {
        Layout::new(1000.0, 760.0)
    }

    #[test]
    fn picking_takes_the_piece_under_the_pointer() {
        let l = layout();
        let sq = named("square 2");
        let tray = [Some(sq), None, Some(sq)];
        assert_eq!(pick(&l, tray, l.slots[0].center(), 0.0).unwrap().slot, 0);
        assert_eq!(pick(&l, tray, l.slots[2].center(), 0.0).unwrap().slot, 2);
        assert_eq!(pick(&l, tray, l.slots[1].center(), 0.0), None);
        assert_eq!(pick(&l, tray, l.board.center(), 0.0), None);
    }

    #[test]
    fn with_the_mouse_the_grabbed_spot_stays_under_the_cursor() {
        let l = layout();
        let sq = named("square 2");
        // The square's bottom-right quarter, in the tray.
        let o = l.tray_origin(0, 2, 2);
        let at = o + vec2(1.5, 1.5) * l.tray_cell;
        let h = pick(&l, [Some(sq), None, None], at, 0.0).unwrap();
        // At board size, the cursor is still on that quarter.
        let rel = (h.pointer - h.origin()) / l.cell;
        assert!((rel - vec2(1.5, 1.5)).length() < 1e-3, "{rel}");
    }

    #[test]
    fn with_a_finger_the_piece_is_drawn_above_it() {
        let l = layout();
        let i3 = named("I3 v");
        let lift = 120.0;
        let at = l.slots[0].center();
        let h = pick(&l, [Some(i3), None, None], at, lift).unwrap();
        let o = h.origin();
        let bottom_mid = o + vec2(0.5, 3.0) * l.cell;
        assert!((bottom_mid - (at - vec2(0.0, lift))).length() < 1e-3);
        // Nothing of the piece is under the finger.
        assert!(o.y + 3.0 * l.cell < h.pointer.y);
    }

    #[test]
    fn with_a_finger_the_piece_moves_further_than_it() {
        let l = layout();
        let i3 = named("I3 v");
        let mut h = pick(&l, [Some(i3), None, None], l.slots[0].center(), 120.0).unwrap();
        let o = h.origin();
        let step = vec2(-100.0, -200.0);
        h.pointer += step;
        assert!((h.origin() - o - step * TOUCH_GAIN).length() < 1e-3);
        // With the mouse it moves exactly as far.
        let mut m = pick(&l, [Some(i3), None, None], l.slots[0].center(), 0.0).unwrap();
        let o = m.origin();
        m.pointer += step;
        assert!((m.origin() - o - step).length() < 1e-3);
    }

    #[test]
    fn a_piece_snaps_to_the_nearest_cell() {
        let l = layout();
        let b = Board::new();
        let sq = named("square 2");
        let at = |x: f32, y: f32| l.cell_pos(x, y);
        assert_eq!(snap(&l, &b, sq, at(3.0, 4.0)), Some((3, 4)));
        assert_eq!(snap(&l, &b, sq, at(3.4, 3.6)), Some((3, 4)));
        // Half off the board's edge still snaps in, if the nearest spot fits.
        assert_eq!(snap(&l, &b, sq, at(-0.3, 6.2)), Some((0, 6)));
        // Too far off: nothing.
        assert_eq!(snap(&l, &b, sq, at(-2.0, 0.0)), None);
        assert_eq!(snap(&l, &b, sq, at(7.0, 0.0)), None);
    }

    #[test]
    fn a_blocked_spot_snaps_to_a_free_one_next_to_it() {
        let l = layout();
        let mut b = Board::new();
        b.place(named("mono"), 3, 4).unwrap();
        let mono = named("mono");
        // Just right of the blocked cell's centre: the free cell to the right.
        assert_eq!(snap(&l, &b, mono, l.cell_pos(3.4, 4.0)), Some((4, 4)));
        // Dead on it: every neighbour is a whole cell away, too far.
        assert_eq!(snap(&l, &b, mono, l.cell_pos(3.0, 4.0)), None);
    }
}
