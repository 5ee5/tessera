//! The game's only source of randomness: a tiny seedable generator, so a seed reproduces a
//! whole game.

/// xorshift64*: small, fast, seedable, and plenty for drawing pieces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        // Avoid the all-zero state, and mix the seed a little.
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// An integer in `0..n`. `n` must not be 0.
    pub fn below(&mut self, n: u64) -> u64 {
        // The high bits are the best mixed; the bias for small `n` is negligible.
        ((self.next_u64() >> 32) * n) >> 32
    }

    /// An index into `weights`, chosen in proportion to its weight. `None` if every weight
    /// is 0 (and then nothing is drawn from the generator).
    pub fn weighted(&mut self, weights: impl Iterator<Item = u32> + Clone) -> Option<usize> {
        let total: u64 = weights.clone().map(u64::from).sum();
        if total == 0 {
            return None;
        }
        let mut pick = self.below(total);
        for (i, w) in weights.enumerate() {
            let w = u64::from(w);
            if pick < w {
                return Some(i);
            }
            pick -= w;
        }
        unreachable!("pick is below the total")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_numbers() {
        let a: Vec<u64> = std::iter::repeat_with({
            let mut r = Rng::new(42);
            move || r.next_u64()
        })
        .take(20)
        .collect();
        let mut r = Rng::new(42);
        assert!(a.iter().all(|&x| x == r.next_u64()));
        assert_ne!(Rng::new(42).next_u64(), Rng::new(43).next_u64());
    }

    #[test]
    fn below_stays_in_range() {
        let mut r = Rng::new(1);
        for n in [1, 2, 7, 100, 1 << 31] {
            for _ in 0..200 {
                assert!(r.below(n) < n);
            }
        }
    }

    #[test]
    fn weighted_follows_the_weights() {
        let mut r = Rng::new(9);
        let weights = [1u32, 0, 3];
        let mut counts = [0u32; 3];
        for _ in 0..4000 {
            counts[r.weighted(weights.iter().copied()).unwrap()] += 1;
        }
        assert_eq!(counts[1], 0);
        // About 1:3, give or take.
        assert!((800..1200).contains(&counts[0]), "{counts:?}");
        assert_eq!(r.weighted([0u32, 0].into_iter()), None);
    }
}
