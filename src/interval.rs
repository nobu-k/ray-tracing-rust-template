//! PROVIDED — intervals of real numbers (book §6.8).

/// The numbers from `min` to `max`. Mostly used for the valid range of a ray's `t`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    pub min: f64,
    pub max: f64,
}

impl Interval {
    /// Contains nothing.
    pub const EMPTY: Self = Self::new(f64::INFINITY, f64::NEG_INFINITY);
    /// Contains everything.
    pub const UNIVERSE: Self = Self::new(f64::NEG_INFINITY, f64::INFINITY);

    pub const fn new(min: f64, max: f64) -> Self {
        Self { min, max }
    }

    pub fn size(&self) -> f64 {
        self.max - self.min
    }

    /// `min <= x <= max`: the end points count.
    pub fn contains(&self, x: f64) -> bool {
        self.min <= x && x <= self.max
    }

    /// `min < x < max`: the end points do not count.
    pub fn surrounds(&self, x: f64) -> bool {
        self.min < x && x < self.max
    }

    /// The number in the interval that is closest to `x`.
    pub fn clamp(&self, x: f64) -> f64 {
        if x < self.min {
            self.min
        } else if x > self.max {
            self.max
        } else {
            x
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn end_points_are_contained_but_not_surrounded() {
        let unit = Interval::new(0.0, 1.0);
        assert!(unit.contains(0.0) && unit.contains(0.5) && unit.contains(1.0));
        assert!(!unit.surrounds(0.0) && unit.surrounds(0.5) && !unit.surrounds(1.0));
        assert!(!unit.contains(1.1) && !unit.surrounds(-0.1));
    }

    #[test]
    fn empty_and_universe() {
        assert!(!Interval::EMPTY.contains(0.0));
        assert!(Interval::UNIVERSE.surrounds(0.0));
        assert!(Interval::EMPTY.size() < 0.0);
    }

    #[test]
    fn clamp_pulls_values_inside() {
        let unit = Interval::new(0.0, 1.0);
        assert_eq!([-2.0, 0.3, 7.0].map(|x| unit.clamp(x)), [0.0, 0.3, 1.0]);
    }
}
