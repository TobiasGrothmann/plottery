use serde::{Deserialize, Serialize};

use super::random::{rand_range, rand_range_i_inclusive};

/// An inclusive `min..=max` interval, e.g. for randomized parameters.
///
/// Not to be confused with `std::ops::Range`, which is not in the prelude.
/// ```
/// # use plottery_lib::*;
/// let radius = Range::new(0.5, 2.0);
/// let r = radius.sample();
/// assert!(radius.contains(r));
/// assert_eq!(radius.lerp(0.5), 1.25);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Range<T> {
    pub min: T,
    pub max: T,
}

impl<T: PartialOrd + Copy> Range<T> {
    /// Swaps `min` and `max` if given in the wrong order.
    pub fn new(min: T, max: T) -> Self {
        if min <= max {
            Self { min, max }
        } else {
            Self { min: max, max: min }
        }
    }

    pub fn contains(&self, value: T) -> bool {
        self.min <= value && value <= self.max
    }

    pub fn clamp(&self, value: T) -> T {
        if value < self.min {
            self.min
        } else if value > self.max {
            self.max
        } else {
            value
        }
    }
}

impl Range<f32> {
    pub fn span(&self) -> f32 {
        self.max - self.min
    }
    /// Linear interpolation, `t` in `0..=1` maps to `min..=max`.
    pub fn lerp(&self, t: f32) -> f32 {
        // the sum can round to a value next to `max`
        if t == 1.0 {
            return self.max;
        }
        self.min + self.span() * t
    }
    /// Uniform random value in the range, see [`rand_range`].
    pub fn sample(&self) -> f32 {
        if self.span() <= 0.0 {
            return self.min;
        }
        rand_range(self.min, self.max)
    }
}

impl Range<i32> {
    /// `max - min`, at most `i32::MAX`.
    pub fn span(&self) -> i32 {
        self.max.saturating_sub(self.min)
    }
    /// Linear interpolation, `t` in `0..=1` maps to `min..=max`, rounded.
    pub fn lerp(&self, t: f32) -> i32 {
        // in f64, which holds every `i32` and the span of every range
        let (min, max) = (self.min as f64, self.max as f64);
        (min + (max - min) * t as f64).round() as i32
    }
    /// Uniform random value in the range, both ends inclusive.
    pub fn sample(&self) -> i32 {
        rand_range_i_inclusive(self.min, self.max)
    }
}

impl Default for Range<f32> {
    fn default() -> Self {
        Self { min: 0.0, max: 1.0 }
    }
}

impl Default for Range<i32> {
    fn default() -> Self {
        Self { min: 0, max: 1 }
    }
}

#[cfg(kani)]
#[path = "range_kani.rs"]
mod kani_proofs;
