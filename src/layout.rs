//! Where everything goes on screen, from the screen's size alone. Pure, so it's tested
//! without a window.
//!
//! - **Tall** (a phone held upright, or a tall window): the score bar on top, the board
//!   under it, and the tray of three pieces in a row under the board.
//! - **Wide** (a desktop window): the score column on the left, the board in the middle,
//!   and the tray of three stacked on the right, next to the mouse hand.

use macroquad::math::{vec2, Rect, Vec2};

use crate::core::{SIZE, TRAY};

/// Taller than wide by this much switches to the tall layout.
const TALL_RATIO: f32 = 1.15;

/// The tall layout's margin at each side of the bed, as a share of the screen's width.
const TALL_SIDE_MARGIN: f32 = 0.07;
/// The share of a tall screen's spare height that goes between the bed and the tray.
const TRAY_GAP_SHARE: f32 = 0.4;

/// The tray draws a shape this many cells wide at most, so the longest (5) has room.
const TRAY_SPAN: f32 = 5.6;
/// Tray pieces are at most this big next to the board's cells.
const TRAY_SCALE: f32 = 0.6;

/// The pause screen's buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Resume,
    Restart,
    Sound,
    Music,
    Motion,
    /// Touch screens only.
    Vibrate,
}

/// The title screen's buttons, and the screens they open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItem {
    Play,
    Gallery,
    Themes,
    Stats,
    Watch,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub width: f32,
    pub height: f32,
    pub tall: bool,
    /// The mortar bed: SIZE × SIZE cells.
    pub board: Rect,
    pub cell: f32,
    /// The score and best, and the title in the wide layout.
    pub hud: Rect,
    /// The tray slots, each the area that picks up its piece.
    pub slots: [Rect; TRAY],
    /// The cell size tray pieces are drawn at.
    pub tray_cell: f32,
    /// The pause button, inside the score area.
    pub pause: Rect,
}

impl Layout {
    pub fn new(width: f32, height: f32) -> Self {
        let (w, h) = (width.max(1.0), height.max(1.0));
        if h > w * TALL_RATIO {
            Self::tall(w, h)
        } else {
            Self::wide(w, h)
        }
    }

    fn tall(w: f32, h: f32) -> Self {
        let m = w.min(h) * 0.05;
        // Wider at the sides, so the bed's frame has room to breathe.
        let side_m = w.min(h) * TALL_SIDE_MARGIN;
        let hud_h = h * 0.11;
        let tray_k = 0.45;
        let side = (w - 2.0 * side_m).min((h - 2.0 * m - hud_h - 2.0 * m) / (1.0 + tray_k));
        let tray_h = side * tray_k;
        let total = hud_h + m + side + m + tray_h;
        // Height to spare: part of it opens the gap above the tray, lowering the pieces
        // towards the thumb and giving a lifted piece room before it reaches the bed.
        let spare = (h - total).max(0.0);
        let tray_gap = m + spare * TRAY_GAP_SHARE;
        let top = (spare * (1.0 - TRAY_GAP_SHARE)) / 2.0;
        let left = (w - side) / 2.0;
        let hud = Rect::new(left, top, side, hud_h);
        let board = Rect::new(left, top + hud_h + m, side, side);
        let ty = board.bottom() + tray_gap;
        let slots = std::array::from_fn(|i| {
            Rect::new(left + side * i as f32 / 3.0, ty, side / 3.0, tray_h)
        });
        // The right end of the score bar.
        let p = hud_h * 0.75;
        let pause = Rect::new(hud.right() - p, hud.y + (hud_h - p) / 2.0, p, p);
        Self::finish(w, h, true, board, hud, slots, pause)
    }

    fn wide(w: f32, h: f32) -> Self {
        let m = w.min(h) * 0.04;
        let side = (h - 2.0 * m).min(w * 0.52);
        let col = ((w - side - 4.0 * m) / 2.0).min(side * 0.55);
        let total = col + m + side + m + col;
        let left = (w - total) / 2.0;
        let top = (h - side) / 2.0;
        let hud = Rect::new(left, top, col, side);
        let board = Rect::new(left + col + m, top, side, side);
        let tx = board.right() + m;
        let slots =
            std::array::from_fn(|i| Rect::new(tx, top + side * i as f32 / 3.0, col, side / 3.0));
        // The foot of the score column.
        let p = (col * 0.4).min(side * 0.12);
        let pause = Rect::new(hud.x, hud.bottom() - p, p, p);
        Self::finish(w, h, false, board, hud, slots, pause)
    }

    fn finish(
        w: f32,
        h: f32,
        tall: bool,
        board: Rect,
        hud: Rect,
        slots: [Rect; TRAY],
        pause: Rect,
    ) -> Self {
        let cell = board.w / SIZE as f32;
        let tray_cell = (slots[0].w.min(slots[0].h) / TRAY_SPAN).min(cell * TRAY_SCALE);
        Self {
            width: w,
            height: h,
            tall,
            board,
            cell,
            hud,
            slots,
            tray_cell,
            pause,
        }
    }

    /// How tall a button is: most of a cell, and never under `min_h` (48 dp on a phone).
    fn button_h(&self, min_h: f32) -> f32 {
        (self.cell * 0.8).max(min_h)
    }

    /// The pause screen's buttons under its heading: Resume and Restart stacked, then the
    /// settings toggles. Three toggles sit side by side; with `vibrate` (touch screens) a
    /// fourth joins them and they go two by two, so every label keeps its size.
    pub fn pause_buttons(&self, min_h: f32, vibrate: bool) -> Vec<(Button, Rect)> {
        let h = self.button_h(min_h);
        let gap = h * 0.25;
        let w = self.board.w * 0.62;
        let heading = self.cell * 1.1;
        let toggles: &[Button] = if vibrate {
            &[
                Button::Sound,
                Button::Music,
                Button::Motion,
                Button::Vibrate,
            ]
        } else {
            &[Button::Sound, Button::Music, Button::Motion]
        };
        let per_row = if vibrate { 2 } else { 3 };
        let rows = 2 + toggles.len().div_ceil(per_row);
        let total = heading + rows as f32 * h + (rows - 1) as f32 * gap;
        let top = self.board.y + (self.board.h - total) / 2.0 + heading;
        let x = self.board.center().x - w / 2.0;
        let row = |i: usize| top + i as f32 * (h + gap);
        let wide = self.board.w * 0.86;
        let tw = (wide - (per_row - 1) as f32 * gap) / per_row as f32;
        let tx = self.board.center().x - wide / 2.0;
        let mut out = vec![
            (Button::Resume, Rect::new(x, row(0), w, h)),
            (Button::Restart, Rect::new(x, row(1), w, h)),
        ];
        for (i, &b) in toggles.iter().enumerate() {
            let (r, c) = (2 + i / per_row, i % per_row);
            out.push((b, Rect::new(tx + c as f32 * (tw + gap), row(r), tw, h)));
        }
        out
    }

    /// Where the pause screen's heading sits: its baseline.
    pub fn pause_heading_y(&self, min_h: f32, vibrate: bool) -> f32 {
        self.pause_buttons(min_h, vibrate)[0].1.y - self.cell * 0.4
    }

    /// The results card's "New panel" button, at the foot of the bed.
    pub fn results_button(&self, min_h: f32) -> Rect {
        let h = self.button_h(min_h);
        let w = self.board.w * 0.62;
        Rect::new(
            self.board.center().x - w / 2.0,
            self.board.bottom() - self.cell * 0.35 - h,
            w,
            h,
        )
    }

    /// The title screen's buttons, under the name: Play across, then Gallery and Themes,
    /// then Stats and Watch.
    pub fn title_buttons(&self, min_h: f32) -> [(MenuItem, Rect); 5] {
        let top = self.cell_pos(0.0, 4.0).y;
        let room = self.board.bottom() - self.cell * 0.2 - top;
        let h = self.button_h(min_h).min(room / 3.5);
        let gap = h * 0.25;
        let y = top + (room - 3.0 * h - 2.0 * gap).max(0.0) / 2.0;
        let wide = self.board.w * 0.76;
        let x = self.board.center().x - wide / 2.0;
        let half = (wide - gap) / 2.0;
        let row = |i: f32| y + i * (h + gap);
        [
            (MenuItem::Play, Rect::new(x, row(0.0), wide, h)),
            (MenuItem::Gallery, Rect::new(x, row(1.0), half, h)),
            (
                MenuItem::Themes,
                Rect::new(x + half + gap, row(1.0), half, h),
            ),
            (MenuItem::Stats, Rect::new(x, row(2.0), half, h)),
            (
                MenuItem::Watch,
                Rect::new(x + half + gap, row(2.0), half, h),
            ),
        ]
    }

    /// The Back button at the foot of a menu screen, where the results card's button sits.
    pub fn menu_back(&self, min_h: f32) -> Rect {
        self.results_button(min_h)
    }

    /// The room on a menu screen between its heading and its Back button.
    fn menu_area(&self, min_h: f32) -> Rect {
        let top = self.board.y + self.cell * 1.3;
        let bottom = self.menu_back(min_h).y - self.cell * 0.3;
        Rect::new(
            self.board.x + self.cell * 0.3,
            top,
            self.board.w - self.cell * 0.6,
            bottom - top,
        )
    }

    /// `cols` × `rows` cells filling the menu area, row by row, with `gap` between them.
    fn menu_grid(&self, min_h: f32, cols: usize, rows: usize, gap: f32) -> Vec<Rect> {
        let a = self.menu_area(min_h);
        let w = (a.w - gap * (cols - 1) as f32) / cols as f32;
        let h = (a.h - gap * (rows - 1) as f32) / rows as f32;
        (0..rows * cols)
            .map(|i| {
                let (c, r) = ((i % cols) as f32, (i / cols) as f32);
                Rect::new(a.x + c * (w + gap), a.y + r * (h + gap), w, h)
            })
            .collect()
    }

    /// The gallery's frames, three across and two down: each a square mosaic with room for
    /// its score and date under it.
    pub fn gallery_frames(&self, min_h: f32) -> Vec<Rect> {
        self.menu_grid(min_h, 3, 2, self.cell * 0.25)
    }

    /// The themes screen's swatches, two by four.
    pub fn theme_swatches(&self, min_h: f32) -> Vec<Rect> {
        self.menu_grid(min_h, 2, 4, self.cell * 0.2)
    }

    /// The top-left of board cell `(x, y)`.
    pub fn cell_pos(&self, x: f32, y: f32) -> Vec2 {
        vec2(self.board.x + x * self.cell, self.board.y + y * self.cell)
    }

    /// Where a `w` × `h` cell shape sits, centred in tray slot `slot`, top-left.
    pub fn tray_origin(&self, slot: usize, w: u8, h: u8) -> Vec2 {
        let r = self.slots[slot];
        let size = vec2(w as f32, h as f32) * self.tray_cell;
        r.center() - size / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(outer: Rect, r: Rect) -> bool {
        let e = 0.01;
        r.x >= outer.x - e
            && r.y >= outer.y - e
            && r.right() <= outer.right() + e
            && r.bottom() <= outer.bottom() + e
    }

    fn overlap(a: Rect, b: Rect) -> bool {
        a.intersect(b).is_some_and(|i| i.w > 0.01 && i.h > 0.01)
    }

    #[test]
    fn phones_and_tall_windows_get_the_tall_layout() {
        assert!(Layout::new(1080.0, 2400.0).tall);
        assert!(Layout::new(600.0, 900.0).tall);
        assert!(!Layout::new(1000.0, 760.0).tall);
        assert!(!Layout::new(800.0, 800.0).tall);
    }

    #[test]
    fn everything_is_on_screen_and_apart() {
        for (w, h) in [
            (1080.0, 2400.0),
            (720.0, 1280.0),
            (1000.0, 760.0),
            (1920.0, 1080.0),
            (640.0, 480.0),
            (800.0, 800.0),
            (300.0, 1000.0),
            (2000.0, 400.0),
        ] {
            let l = Layout::new(w, h);
            let screen = Rect::new(0.0, 0.0, w, h);
            let mut parts = vec![l.board, l.hud];
            parts.extend(l.slots);
            for (i, &a) in parts.iter().enumerate() {
                assert!(inside(screen, a), "{w}×{h}: {a:?} off screen");
                for &b in &parts[i + 1..] {
                    assert!(!overlap(a, b), "{w}×{h}: {a:?} overlaps {b:?}");
                }
            }
            assert!(inside(l.hud, l.pause));
            assert!((l.board.w - l.board.h).abs() < 0.01);
            assert!(l.tray_cell <= l.cell * TRAY_SCALE + 0.01);
        }
    }

    #[test]
    fn the_longest_piece_fits_its_slot() {
        for (w, h) in [(1080.0, 2400.0), (1000.0, 760.0), (2000.0, 400.0)] {
            let l = Layout::new(w, h);
            for slot in 0..TRAY {
                for (pw, ph) in [(5, 1), (1, 5), (3, 3)] {
                    let o = l.tray_origin(slot, pw, ph);
                    let r = Rect::new(o.x, o.y, pw as f32 * l.tray_cell, ph as f32 * l.tray_cell);
                    assert!(inside(l.slots[slot], r), "{w}×{h} slot {slot} {pw}×{ph}");
                }
            }
        }
    }

    #[test]
    fn buttons_are_inside_the_bed_apart_and_tall_enough() {
        for (w, h, min_h) in [
            (1080.0, 2400.0, 126.0),
            (720.0, 1280.0, 96.0),
            (1000.0, 760.0, 48.0),
            (640.0, 480.0, 48.0),
        ] {
            let l = Layout::new(w, h);
            for vibrate in [false, true] {
                let buttons = l.pause_buttons(min_h, vibrate);
                assert_eq!(buttons.len(), if vibrate { 6 } else { 5 });
                let rects: Vec<Rect> = buttons.iter().map(|b| b.1).collect();
                for (i, &r) in rects.iter().enumerate() {
                    assert!(inside(l.board, r), "{w}×{h}: {r:?}");
                    assert!(r.h >= min_h);
                    for &o in &rects[i + 1..] {
                        assert!(!overlap(r, o));
                    }
                }
                assert!(l.pause_heading_y(min_h, vibrate) > l.board.y);
            }
            let again = l.results_button(min_h);
            assert!(inside(l.board, again) && again.h >= min_h);
        }
    }

    #[test]
    fn menu_screens_fit_inside_the_bed_without_overlaps() {
        for (w, h, min_h) in [
            (1080.0, 2340.0, 126.0),
            (720.0, 1280.0, 96.0),
            (1000.0, 760.0, 48.0),
            (640.0, 480.0, 48.0),
        ] {
            let l = Layout::new(w, h);
            let back = l.menu_back(min_h);
            let title: Vec<Rect> = l.title_buttons(min_h).iter().map(|b| b.1).collect();
            for group in [title, l.gallery_frames(min_h), l.theme_swatches(min_h)] {
                for (i, &r) in group.iter().enumerate() {
                    assert!(inside(l.board, r), "{w}×{h}: {r:?}");
                    assert!(r.w > 0.0 && r.h > 0.0);
                    assert!(
                        !overlap(r, back) || group.len() == 5,
                        "{w}×{h}: {r:?} hits Back"
                    );
                    for &o in &group[i + 1..] {
                        assert!(!overlap(r, o), "{w}×{h}: {r:?} overlaps {o:?}");
                    }
                }
            }
            // The name's tiles (row 2.5 to 3.5) stay clear of the title's buttons.
            let name_bottom = l.cell_pos(0.0, 3.5).y;
            assert!(l.title_buttons(min_h).iter().all(|b| b.1.y >= name_bottom));
        }
    }

    #[test]
    fn the_board_gets_most_of_a_phone() {
        let l = Layout::new(1080.0, 2400.0);
        assert!(l.board.w > 1080.0 * 0.85);
    }
}
