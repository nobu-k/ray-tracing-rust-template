//! PROVIDED — random numbers (book §8.1).
//!
//! Short names for what a ray tracer needs most from the [`rand`] crate. You can use
//! the rest of `rand` directly, for example `rand::random_bool(0.5)`.

/// A random number, uniform in `[0, 1)`. The book calls this `random_double()`.
pub fn random_f64() -> f64 {
    rand::random()
}

/// A random number, uniform in `[min, max)`. Panics unless `min < max`.
pub fn random_f64_range(min: f64, max: f64) -> f64 {
    rand::random_range(min..max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_stay_in_range() {
        for _ in 0..10_000 {
            assert!((0.0..1.0).contains(&random_f64()));
            assert!((-5.0..5.0).contains(&random_f64_range(-5.0, 5.0)));
        }
    }
}
