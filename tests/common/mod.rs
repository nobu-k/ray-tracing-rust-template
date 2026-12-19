//! Helpers for the chapter tests.

#![allow(dead_code)] // Not every chapter uses every helper.

use raytracer::*;

#[track_caller]
pub fn assert_near(actual: f64, expected: f64, tolerance: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{what}: expected {expected}, got {actual}"
    );
}

#[track_caller]
pub fn assert_vec_near(actual: Vec3, expected: Vec3, tolerance: f64, what: &str) {
    assert!(
        (actual - expected).length() <= tolerance,
        "{what}: expected {expected}, got {actual}"
    );
}

/// The average of `n` calls to `sample`.
pub fn average(n: u32, sample: impl Fn() -> Vec3) -> Vec3 {
    (0..n).map(|_| sample()).sum::<Vec3>() / f64::from(n)
}

pub fn gray() -> Lambertian {
    Lambertian::new(Color::new(0.5, 0.5, 0.5))
}
