//! EXERCISES — random directions and points.
//!
//! Useful tools: `Vec3::random_range(min, max)`, `random_f64_range(min, max)`,
//! `v.length_squared()`, `v.unit_vector()` and Rust's `loop { .. }`.

use crate::random::random_f64_range;
use crate::vec3::Vec3;

/// A random unit vector, with every direction equally likely (§9.1).
///
/// Use the rejection method: pick points in a cube until one falls inside the unit
/// sphere, then normalize it. Also reject points extremely close to the center
/// (length squared below about `1e-160`), which cannot be normalized reliably.
pub fn random_unit_vector() -> Vec3 {
    todo!("§9.1: random_unit_vector")
}

/// A random unit vector on the same side of the surface as `normal` (§9.1).
pub fn random_on_hemisphere(normal: Vec3) -> Vec3 {
    todo!("§9.1: random_on_hemisphere")
}

/// A random point inside the unit disk, in the plane `z = 0` (§13.2).
///
/// This is the rejection method again, one dimension lower.
pub fn random_in_unit_disk() -> Vec3 {
    todo!("§13.2: random_in_unit_disk")
}
