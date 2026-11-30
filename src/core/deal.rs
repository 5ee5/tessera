//! Dealing three pieces so that the deal can always be played out. See docs/DEALING.md.
//!
//! The method, in order:
//! 1. **Draw:** three shapes by weight. If the three can all be placed in some order
//!    (counting the lines that clear between placements), that's the deal. Up to
//!    [`DRAW_TRIES`] draws.
//! 2. **Build:** choose slot by slot, each by weight among the shapes that keep the deal so
//!    far solvable, backing out of a choice that leaves no way to finish. This finds a
//!    solvable deal whenever one exists.
//!
//! Building can't fail on a board the game can reach. Every reachable board has an empty
//! cell (a full board would have cleared), and then three monos can always be played out:
//! the first mono either clears a line, which leaves at least eight empty cells, or its row
//! still has another hole, and the same goes for the second. So the last resort, three
//! plain draws, is only there for a completely full board, which play never produces.
//!
//! The generator is the only randomness, and each step uses it in a fixed order, so the
//! same seed and the same board always give the same deal.

use super::board::{fits_anywhere, place_bits, positions};
use super::rng::Rng;
use super::shape::{ShapeId, SHAPES};

/// Plain weighted draws before building a deal slot by slot.
pub const DRAW_TRIES: u32 = 16;

/// How a deal was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// A plain draw, solvable on the given try (1-based).
    Drawn(u32),
    /// Built slot by slot.
    Built,
    /// No solvable deal exists (only on a full board, which play never reaches).
    Hopeless,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deal {
    pub shapes: [ShapeId; 3],
    pub method: Method,
}

/// Whether every shape in `shapes` can be placed on `bits`, in some order, clearing lines
/// as they fill.
pub fn solvable(bits: u64, shapes: &[ShapeId]) -> bool {
    match shapes {
        [] => true,
        [only] => fits_anywhere(bits, &SHAPES[*only as usize]),
        _ => (0..shapes.len()).any(|i| {
            // The same shape twice gives the same subtree.
            if shapes[..i].contains(&shapes[i]) {
                return false;
            }
            let mut rest = shapes.to_vec();
            let id = rest.remove(i);
            positions(bits, &SHAPES[id as usize]).any(|(_, _, m)| {
                let (after, _) = place_bits(bits, m);
                solvable(after, &rest)
            })
        }),
    }
}

fn weights() -> impl Iterator<Item = u32> + Clone {
    SHAPES.iter().map(|s| s.weight)
}

fn draw(rng: &mut Rng) -> ShapeId {
    rng.weighted(weights()).expect("every shape has a weight") as ShapeId
}

/// Deals three pieces for a board with occupancy `bits`.
pub fn deal(rng: &mut Rng, bits: u64) -> Deal {
    for t in 1..=DRAW_TRIES {
        let shapes = [draw(rng), draw(rng), draw(rng)];
        if solvable(bits, &shapes) {
            return Deal {
                shapes,
                method: Method::Drawn(t),
            };
        }
    }
    if let Some(shapes) = build(rng, bits, &mut Vec::new()) {
        return Deal {
            shapes,
            method: Method::Built,
        };
    }
    Deal {
        shapes: [draw(rng), draw(rng), draw(rng)],
        method: Method::Hopeless,
    }
}

/// Chooses the remaining slots after `chosen`, each by weight among the shapes that keep
/// the deal solvable. Returns `None` if no choice can be finished.
fn build(rng: &mut Rng, bits: u64, chosen: &mut Vec<ShapeId>) -> Option<[ShapeId; 3]> {
    if chosen.len() == 3 {
        return Some([chosen[0], chosen[1], chosen[2]]);
    }
    let mut open: Vec<u32> = SHAPES
        .iter()
        .enumerate()
        .map(|(id, s)| {
            chosen.push(id as ShapeId);
            let ok = solvable(bits, chosen);
            chosen.pop();
            if ok {
                s.weight
            } else {
                0
            }
        })
        .collect();
    while let Some(i) = rng.weighted(open.iter().copied()) {
        chosen.push(i as ShapeId);
        if let Some(done) = build(rng, bits, chosen) {
            return Some(done);
        }
        chosen.pop();
        open[i] = 0;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::board::Lines;

    fn id(name: &str) -> ShapeId {
        SHAPES.iter().position(|s| s.name == name).unwrap() as ShapeId
    }

    /// A board filled at random to about `fill` (0..1), from `seed`. A line that came out
    /// full gets one cell opened, so it's a board play could reach, and a crowded one.
    fn random_board(seed: u64, fill: f64) -> u64 {
        let mut r = Rng::new(seed);
        let mut bits = 0u64;
        for i in 0..64 {
            if (r.below(1000) as f64) < fill * 1000.0 {
                bits |= 1 << i;
            }
        }
        loop {
            let full = Lines::of(bits);
            if let Some(y) = full.row_indices().next() {
                bits &= !(1 << (y as u64 * 8 + r.below(8)));
            } else if let Some(x) = full.col_indices().next() {
                bits &= !(1 << (r.below(8) * 8 + x as u64));
            } else {
                return bits;
            }
        }
    }

    /// Every deal of three, ignoring order.
    fn all_triples() -> impl Iterator<Item = [ShapeId; 3]> {
        let n = SHAPES.len() as ShapeId;
        (0..n).flat_map(move |a| (a..n).flat_map(move |b| (b..n).map(move |c| [a, b, c])))
    }

    /// Brute force: every order and every position, with no shortcuts.
    fn brute(bits: u64, shapes: &[ShapeId]) -> bool {
        if shapes.is_empty() {
            return true;
        }
        (0..shapes.len()).any(|i| {
            let mut rest = shapes.to_vec();
            let s = rest.remove(i);
            (0..64u32).any(|p| {
                let Some(m) = SHAPES[s as usize].at((p % 8) as u8, (p / 8) as u8) else {
                    return false;
                };
                m & bits == 0 && brute(place_bits(bits, m).0, &rest)
            })
        })
    }

    #[test]
    fn an_empty_board_takes_anything() {
        assert!(all_triples().all(|t| solvable(0, &t)));
    }

    #[test]
    fn a_clear_can_make_room_for_the_next_piece() {
        // Row 0 is open at its last two cells. Every other row has two holes, in columns 0 to
        // 5, two or more per column, so filling one of them clears nothing. The domino fills
        // row 0 and clears it, and then there is room for the I4.
        let mut bits = !0b1100_0000u64;
        for y in 1..8 {
            for x in [(y - 1) % 6, (y + 2) % 6] {
                bits &= !(1 << (y * 8 + x));
            }
        }
        assert_eq!(Lines::of(bits).count(), 0);
        assert!(solvable(bits, &[id("I4 h"), id("domino h")]));
        assert!(brute(bits, &[id("I4 h"), id("domino h")]));
        // A mono clears nothing there, so the I4 never fits.
        assert!(!solvable(bits, &[id("I4 h"), id("mono")]));
        assert!(!brute(bits, &[id("I4 h"), id("mono")]));
    }

    #[test]
    fn the_solver_agrees_with_brute_force() {
        let mut r = Rng::new(5);
        for seed in 0..60 {
            let bits = random_board(seed, 0.35 + (seed % 5) as f64 * 0.1);
            for _ in 0..20 {
                let t = [
                    r.below(SHAPES.len() as u64) as ShapeId,
                    r.below(SHAPES.len() as u64) as ShapeId,
                    r.below(SHAPES.len() as u64) as ShapeId,
                ];
                assert_eq!(solvable(bits, &t), brute(bits, &t), "{bits:#x} {t:?}");
            }
        }
    }

    #[test]
    fn same_seed_same_deals() {
        for seed in [0, 1, 99, u64::MAX] {
            let (mut a, mut b) = (Rng::new(seed), Rng::new(seed));
            for k in 0..40 {
                let bits = random_board(k, 0.5);
                assert_eq!(deal(&mut a, bits), deal(&mut b, bits));
            }
        }
        let deals = |seed| {
            let mut r = Rng::new(seed);
            (0..10).map(|_| deal(&mut r, 0).shapes).collect::<Vec<_>>()
        };
        assert_ne!(deals(1), deals(2));
    }

    #[test]
    fn every_deal_is_solvable() {
        let mut r = Rng::new(77);
        let (mut drawn, mut built) = (0, 0);
        for seed in 0..400 {
            let fill = 0.5 + (seed % 10) as f64 * 0.05;
            let bits = random_board(seed, fill);
            let d = deal(&mut r, bits);
            match d.method {
                Method::Drawn(_) => drawn += 1,
                Method::Built => built += 1,
                Method::Hopeless => panic!("{bits:#x} {d:?}"),
            }
            assert!(brute(bits, &d.shapes), "{bits:#x} {d:?}");
        }
        // The boards are crowded enough that some deals had to be built.
        assert!(drawn > 0 && built > 0, "drawn {drawn}, built {built}");
    }

    #[test]
    fn three_monos_fit_on_any_board_with_a_hole() {
        let mono = id("mono");
        for seed in 0..500 {
            let bits = random_board(seed, 0.97);
            assert!(solvable(bits, &[mono; 3]), "{bits:#x}");
        }
    }

    #[test]
    fn only_a_full_board_is_hopeless() {
        let d = deal(&mut Rng::new(3), u64::MAX);
        assert_eq!(d.method, Method::Hopeless);
    }
}
