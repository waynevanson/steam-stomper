//! Small deterministic RNG so random events are reproducible and serialisable.

use serde::{Deserialize, Serialize};

/// SplitMix64 generator. Deterministic across platforms and runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rng {
    state: u64,
}

impl Default for Rng {
    fn default() -> Self {
        Self::new(0x853C_49E6_748F_EA9B)
    }
}

impl Rng {
    /// Create a deterministic generator from `seed`.
    ///
    /// ```
    /// use clicker_core::Rng;
    ///
    /// let mut first = Rng::new(42);
    /// let mut second = Rng::new(42);
    /// assert_eq!(first.next_u64(), second.next_u64());
    /// ```
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Return the next raw 64-bit output.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform float in `[0, 1)`.
    pub fn next_f64(&mut self) -> f64 {
        const SCALE: f64 = 1.0 / ((1u64 << 53) as f64);
        (self.next_u64() >> 11) as f64 * SCALE
    }

    /// Uniform float in `[min, max)`. Returns a finite value even for bad input.
    pub fn range(&mut self, min: f64, max: f64) -> f64 {
        if !min.is_finite() && !max.is_finite() {
            return 0.0;
        }
        let min = if min.is_finite() { min } else { 0.0 };
        let max = if max.is_finite() { max } else { min };
        if max <= min {
            return min;
        }
        min + (max - min) * self.next_f64()
    }

    /// Pick an index with probability proportional to `weights`. Non-positive
    /// and non-finite weights are ignored.
    pub fn weighted_index(&mut self, weights: &[f64]) -> Option<usize> {
        let mut total = 0.0;
        let mut last_positive = None;
        for (index, weight) in weights.iter().enumerate() {
            if weight.is_finite() && *weight > 0.0 {
                total += *weight;
                last_positive = Some(index);
            }
        }
        if total <= 0.0 {
            return None;
        }
        let mut roll = self.next_f64() * total;
        for (index, weight) in weights.iter().enumerate() {
            if !weight.is_finite() || *weight <= 0.0 {
                continue;
            }
            if roll < *weight {
                return Some(index);
            }
            roll -= *weight;
        }
        last_positive
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_gives_same_sequence() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..16 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn ranges_stay_within_bounds() {
        let mut rng = Rng::new(7);
        for _ in 0..100 {
            let value = rng.next_f64();
            assert!((0.0..1.0).contains(&value));
            let ranged = rng.range(5.0, 10.0);
            assert!((5.0..=10.0).contains(&ranged));
            assert_eq!(rng.range(3.0, 2.0), 3.0);
            assert_eq!(rng.range(f64::NAN, f64::NAN), 0.0);
        }
    }

    #[test]
    fn weighted_index_ignores_non_positive_weights() {
        let mut rng = Rng::new(99);
        assert_eq!(rng.weighted_index(&[0.0, -1.0, f64::NAN]), None);
        for _ in 0..50 {
            assert_eq!(rng.weighted_index(&[0.0, 0.0, 5.0]), Some(2));
        }
        for _ in 0..50 {
            let index = rng.weighted_index(&[1.0, 3.0]).unwrap();
            assert!(index < 2);
        }
    }
}
