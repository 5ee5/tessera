//! Touches to pointer events. This is pure: touch phases and positions go in and pointer
//! events come out, so it's tested without a window. `mod.rs` feeds it macroquad's touch
//! events once a frame.
//!
//! One finger works the game. It presses, drags and lets go, as the mouse button does, and
//! other fingers are ignored until it lifts. A piece carried by a finger is drawn
//! [`LIFT_DP`] above the fingertip (see `drag.rs`), so the finger never hides it.

use macroquad::math::Vec2;

use super::Pointer;

/// How far above the fingertip a carried piece is drawn, in dp (about 1/160 inch): well
/// clear of the finger, so the piece floats where you can see it and where it will land.
pub const LIFT_DP: f32 = 136.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Started,
    Moved,
    Ended,
    Cancelled,
}

/// Follows one finger at a time.
#[derive(Default)]
pub struct Touch {
    finger: Option<u64>,
}

impl Touch {
    /// The lift in touch pixels, for a screen with `px_per_dp` pixels to the dp.
    pub fn lift(px_per_dp: f32) -> f32 {
        LIFT_DP * px_per_dp
    }

    /// One touch event. A start that went missing is tolerated: a move with no finger down
    /// starts one, and an end with no finger down is a quick tap.
    pub fn feed(&mut self, id: u64, phase: Phase, at: Vec2, out: &mut Vec<Pointer>) {
        match (phase, self.finger) {
            (Phase::Started | Phase::Moved, None) => {
                self.finger = Some(id);
                out.push(Pointer::Down(at));
            }
            (Phase::Moved, Some(f)) if f == id => out.push(Pointer::Move(at)),
            (Phase::Ended, Some(f)) if f == id => {
                self.finger = None;
                out.push(Pointer::Up(at));
            }
            (Phase::Ended, None) => {
                out.push(Pointer::Down(at));
                out.push(Pointer::Up(at));
            }
            (Phase::Cancelled, Some(f)) if f == id => {
                self.finger = None;
                out.push(Pointer::Cancel);
            }
            // Another finger, or a second start: ignored.
            _ => {}
        }
    }

    /// Lets go of the finger, as when the app is switched away from mid-touch.
    pub fn reset(&mut self, out: &mut Vec<Pointer>) {
        if self.finger.take().is_some() {
            out.push(Pointer::Cancel);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::math::vec2;

    const A: Vec2 = vec2(100.0, 900.0);
    const B: Vec2 = vec2(400.0, 300.0);

    fn run(events: &[(u64, Phase, Vec2)]) -> Vec<Pointer> {
        let mut t = Touch::default();
        let mut out = Vec::new();
        for &(id, phase, at) in events {
            t.feed(id, phase, at, &mut out);
        }
        out
    }

    #[test]
    fn a_drag_presses_moves_and_lets_go() {
        let out = run(&[
            (1, Phase::Started, A),
            (1, Phase::Moved, B),
            (1, Phase::Ended, B),
        ]);
        assert_eq!(out, [Pointer::Down(A), Pointer::Move(B), Pointer::Up(B)]);
    }

    #[test]
    fn a_second_finger_is_ignored() {
        let out = run(&[
            (1, Phase::Started, A),
            (2, Phase::Started, B),
            (2, Phase::Moved, A),
            (2, Phase::Ended, A),
            (1, Phase::Ended, A),
        ]);
        assert_eq!(out, [Pointer::Down(A), Pointer::Up(A)]);
    }

    #[test]
    fn a_tap_within_one_frame_still_counts() {
        assert_eq!(
            run(&[(7, Phase::Ended, A)]),
            [Pointer::Down(A), Pointer::Up(A)]
        );
    }

    #[test]
    fn a_move_without_a_start_starts_the_drag() {
        assert_eq!(
            run(&[(3, Phase::Moved, A), (3, Phase::Moved, B)]),
            [Pointer::Down(A), Pointer::Move(B)]
        );
    }

    #[test]
    fn a_cancelled_touch_cancels() {
        let out = run(&[(1, Phase::Started, A), (1, Phase::Cancelled, A)]);
        assert_eq!(out, [Pointer::Down(A), Pointer::Cancel]);
    }

    #[test]
    fn switching_away_lets_go_of_the_finger() {
        let mut t = Touch::default();
        let mut out = Vec::new();
        t.feed(1, Phase::Started, A, &mut out);
        t.reset(&mut out);
        t.reset(&mut out);
        assert_eq!(out, [Pointer::Down(A), Pointer::Cancel]);
        // The next touch starts afresh.
        out.clear();
        t.feed(2, Phase::Started, B, &mut out);
        assert_eq!(out, [Pointer::Down(B)]);
    }

    #[test]
    fn the_lift_scales_with_the_screen() {
        assert_eq!(Touch::lift(1.0), LIFT_DP);
        assert_eq!(Touch::lift(2.625), LIFT_DP * 2.625);
    }
}
