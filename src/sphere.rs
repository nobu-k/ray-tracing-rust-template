//! EXERCISE — intersecting a ray with a sphere (book §5 and §6).

use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::Point3;

pub struct Sphere {
    center: Point3,
    radius: f64,
    material: Box<dyn Material>,
}

impl Sphere {
    /// Creates a sphere. A negative radius is treated as zero.
    pub fn new(center: Point3, radius: f64, material: impl Material + 'static) -> Self {
        Self {
            center,
            radius: radius.max(0.0),
            material: Box::new(material),
        }
    }
}

impl Hittable for Sphere {
    /// Solves the ray-sphere equation, which is quadratic in `t`.
    ///
    /// Build this up along with the book:
    ///
    /// - §5.1: return `None` if the equation has no solution. Otherwise return the
    ///   smaller solution, with `HitRecord::new(ray, t, outward_normal, material)`.
    ///   Pass `self.material.as_ref()` as the material.
    /// - §6.1: the outward normal is a *unit* vector from the center to the hit
    ///   point. (You can pass `Vec3::ZERO` until you get there.)
    /// - §6.2: simplify the equation by substituting `b = -2h`.
    /// - §6.3: only accept solutions that `ray_t` surrounds. If the smaller one is
    ///   out of range, the larger one may still be fine.
    fn hit(&self, ray: &Ray, ray_t: Interval) -> Option<HitRecord<'_>> {
        todo!("§5.1: Sphere::hit")
    }
}
