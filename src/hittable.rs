//! Things that a ray can hit (book §6.3 to §6.5).
//!
//! The types are provided. The EXERCISES are [`HitRecord::new`] and
//! [`HittableList::hit`].

use crate::interval::Interval;
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

/// What we know about the point where a ray hit a surface.
///
/// The `'a` says that the record borrows its material from the object that was hit,
/// so it cannot outlive that object. You should not have to write it yourself.
#[derive(Clone, Copy, Debug)]
pub struct HitRecord<'a> {
    /// Where the ray hit.
    pub point: Point3,
    /// The unit normal at that point. It always points **against** the ray.
    pub normal: Vec3,
    /// The ray parameter: `point == ray.at(t)`.
    pub t: f64,
    /// Whether the ray hit the outside of the surface.
    pub front_face: bool,
    /// What the surface is made of. Needed from §10 on.
    pub material: &'a dyn Material,
}

impl<'a> HitRecord<'a> {
    /// Records that `ray` hit something at parameter `t`.
    ///
    /// `outward_normal` is a unit vector that points out of the object, no matter
    /// which side the ray came from. This function has to work out `front_face`, and
    /// flip the normal if the ray came from the inside. (It does the job of the
    /// book's `set_face_normal()`.)
    pub fn new(ray: &Ray, t: f64, outward_normal: Vec3, material: &'a dyn Material) -> Self {
        // TODO(§6.4): this is only right for rays that come from outside.
        let front_face = true;
        let normal = outward_normal;

        Self {
            point: ray.at(t),
            normal,
            t,
            front_face,
            material,
        }
    }
}

/// Anything that a ray can hit.
///
/// The book's `hit()` returns a `bool` and fills in a `hit_record&`. In Rust, an
/// `Option` says both at once: `None` is a miss, `Some(hit)` is a hit.
///
/// (`Send + Sync` allow several threads to share a scene. The template does not do
/// that, but you may want to. Ordinary structs satisfy them automatically.)
pub trait Hittable: Send + Sync {
    /// Finds the first hit along `ray` whose parameter `t` lies within `ray_t`.
    fn hit(&self, ray: &Ray, ray_t: Interval) -> Option<HitRecord<'_>>;
}

/// PROVIDED — a world without any objects.
///
/// It lets you render the sky before you have written [`HittableList::hit`].
#[derive(Clone, Copy, Debug, Default)]
pub struct EmptyWorld;

impl Hittable for EmptyWorld {
    fn hit(&self, _ray: &Ray, _ray_t: Interval) -> Option<HitRecord<'_>> {
        None
    }
}

/// A collection of objects that behaves like a single one.
#[derive(Default)]
pub struct HittableList {
    pub objects: Vec<Box<dyn Hittable>>,
}

impl HittableList {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an object. The list takes ownership and does the boxing for you.
    pub fn add(&mut self, object: impl Hittable + 'static) {
        self.objects.push(Box::new(object));
    }
}

impl Hittable for HittableList {
    /// Finds the hit that is closest to the ray's origin, among all objects.
    ///
    /// Hint: once something was hit, only closer hits matter. How can you use
    /// `ray_t` to say that to the remaining objects?
    fn hit(&self, ray: &Ray, ray_t: Interval) -> Option<HitRecord<'_>> {
        todo!("§6.5: HittableList::hit")
    }
}
