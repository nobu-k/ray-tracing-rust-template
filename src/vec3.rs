//! PROVIDED — 3D vectors (book §3).
//!
//! [`Vec3`] doubles as a point ([`Point3`]) and as a color
//! ([`Color`](crate::Color)), as in the book.
//!
//! | Book (C++)           | Here                 |
//! |----------------------|----------------------|
//! | `v.x()`              | `v.x`                |
//! | `dot(u, v)`          | `u.dot(v)`           |
//! | `cross(u, v)`        | `u.cross(v)`         |
//! | `unit_vector(v)`     | `v.unit_vector()`    |
//! | `vec3::random(a, b)` | `Vec3::random_range(a, b)` |

use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use crate::random::{random_f64, random_f64_range};

/// Three `f64` components. It is `Copy`, so you never need to borrow or clone it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// A position in space. Only the name differs from [`Vec3`].
pub type Point3 = Vec3;

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const ONE: Self = Self::new(1.0, 1.0, 1.0);

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// A vector whose components are each uniform in `[0, 1)`.
    pub fn random() -> Self {
        Self::new(random_f64(), random_f64(), random_f64())
    }

    /// A vector whose components are each uniform in `[min, max)`.
    pub fn random_range(min: f64, max: f64) -> Self {
        Self::new(
            random_f64_range(min, max),
            random_f64_range(min, max),
            random_f64_range(min, max),
        )
    }

    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }

    pub fn length_squared(self) -> f64 {
        self.dot(self)
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    /// The vector of length 1 that points the same way.
    pub fn unit_vector(self) -> Self {
        self / self.length()
    }

    /// True if every component is very close to zero (book §10.3).
    pub fn near_zero(self) -> bool {
        const EPSILON: f64 = 1e-8;
        self.x.abs() < EPSILON && self.y.abs() < EPSILON && self.z.abs() < EPSILON
    }
}

impl fmt::Display for Vec3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

// -v
impl Neg for Vec3 {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

// u + v
impl Add for Vec3 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

// u - v
impl Sub for Vec3 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

// u * v, component by component. This is how colors filter each other.
impl Mul for Vec3 {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self::new(self.x * other.x, self.y * other.y, self.z * other.z)
    }
}

// v * t
impl Mul<f64> for Vec3 {
    type Output = Self;

    fn mul(self, t: f64) -> Self {
        Self::new(self.x * t, self.y * t, self.z * t)
    }
}

// t * v
impl Mul<Vec3> for f64 {
    type Output = Vec3;

    fn mul(self, v: Vec3) -> Vec3 {
        v * self
    }
}

// v / t
impl Div<f64> for Vec3 {
    type Output = Self;

    fn div(self, t: f64) -> Self {
        Self::new(self.x / t, self.y / t, self.z / t)
    }
}

// u += v
impl AddAssign for Vec3 {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

// u -= v
impl SubAssign for Vec3 {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

// u *= v, component by component
impl MulAssign for Vec3 {
    fn mul_assign(&mut self, other: Self) {
        *self = *self * other;
    }
}

// v *= t
impl MulAssign<f64> for Vec3 {
    fn mul_assign(&mut self, t: f64) {
        *self = *self * t;
    }
}

// v /= t
impl DivAssign<f64> for Vec3 {
    fn div_assign(&mut self, t: f64) {
        *self = *self / t;
    }
}

// vectors.sum::<Vec3>()
impl Sum for Vec3 {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, Add::add)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const U: Vec3 = Vec3::new(1.0, 2.0, 3.0);
    const V: Vec3 = Vec3::new(4.0, -5.0, 6.0);

    #[test]
    fn arithmetic_operators() {
        assert_eq!(-U, Vec3::new(-1.0, -2.0, -3.0));
        assert_eq!(U + V, Vec3::new(5.0, -3.0, 9.0));
        assert_eq!(U - V, Vec3::new(-3.0, 7.0, -3.0));
        assert_eq!(U * V, Vec3::new(4.0, -10.0, 18.0));
        assert_eq!(U * 2.0, Vec3::new(2.0, 4.0, 6.0));
        assert_eq!(2.0 * U, U * 2.0);
        assert_eq!(U / 2.0, Vec3::new(0.5, 1.0, 1.5));
    }

    #[test]
    fn assignment_operators() {
        let mut w = U;
        w += V;
        assert_eq!(w, U + V);
        w -= V;
        assert_eq!(w, U);
        w *= V;
        assert_eq!(w, U * V);
        w *= 2.0;
        assert_eq!(w, U * V * 2.0);
        w /= 2.0;
        assert_eq!(w, U * V);
    }

    #[test]
    fn products_and_lengths() {
        assert_eq!(U.dot(V), 12.0);
        assert_eq!(U.cross(V), Vec3::new(27.0, 6.0, -13.0));
        assert_eq!(Vec3::new(2.0, 3.0, 6.0).length(), 7.0);
        assert_eq!(
            Vec3::new(0.0, 0.0, 9.0).unit_vector(),
            Vec3::new(0.0, 0.0, 1.0)
        );
        assert_eq!([U, V, U].into_iter().sum::<Vec3>(), U + V + U);
    }

    #[test]
    fn near_zero_needs_every_component_to_be_small() {
        assert!(Vec3::new(1e-9, -1e-9, 0.0).near_zero());
        assert!(!Vec3::new(1e-9, -1e-9, 0.1).near_zero());
    }
}
