//! A starter template for [_Ray Tracing in One Weekend_][book] in Rust.
//!
//! The supporting code is written for you; the ray tracing itself is not. See
//! `README.md` for the order in which to fill in the blanks.
//!
//! | Provided (just use it)                           | Yours to write                        |
//! |--------------------------------------------------|---------------------------------------|
//! | [`vec3`], [`ray`], [`interval`], [`random`], [`image`] | [`camera`], [`hittable`], [`sphere`]  |
//! |                                                  | [`material`], [`optics`], [`sampling`] |
//! |                                                  | gamma correction in [`color`]         |
//!
//! [book]: https://raytracing.github.io/books/RayTracingInOneWeekend.html

// The blanks leave parameters, imports and fields unused. Delete this line when you
// have filled them all in, so that the compiler can point out real leftovers.
#![allow(unused_variables, unused_imports, dead_code)]

pub mod camera;
pub mod color;
pub mod hittable;
pub mod image;
pub mod interval;
pub mod material;
pub mod optics;
pub mod random;
pub mod ray;
pub mod sampling;
pub mod sphere;
pub mod vec3;

// Re-export the common types, so that `use raytracer::*;` is all a scene needs.
pub use camera::{Camera, CameraConfig};
pub use color::Color;
pub use hittable::{EmptyWorld, HitRecord, Hittable, HittableList};
pub use image::Image;
pub use interval::Interval;
pub use material::{Dielectric, Lambertian, Material, Metal, Scatter};
pub use random::{random_f64, random_f64_range};
pub use ray::Ray;
pub use sphere::Sphere;
pub use vec3::{Point3, Vec3};
