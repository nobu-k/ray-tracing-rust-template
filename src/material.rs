//! What surfaces are made of, and how they scatter light (book §10 and §11).
//!
//! The types are provided. The EXERCISES are the three `scatter` methods.
//!
//! You can ignore this file until §10. The scenes before that already give their
//! spheres a material, but nothing looks at it yet.

use std::fmt::Debug;

use crate::color::Color;
use crate::hittable::HitRecord;
use crate::optics::{reflect, reflectance, refract};
use crate::random::random_f64;
use crate::ray::Ray;
use crate::sampling::random_unit_vector;

/// The result of light bouncing off (or passing through) a surface.
#[derive(Clone, Copy, Debug)]
pub struct Scatter {
    /// How much of each color survives the bounce.
    pub attenuation: Color,
    /// Where the light goes next. It starts at the hit point.
    pub ray: Ray,
}

pub trait Material: Debug + Send + Sync {
    /// Decides what happens to `ray_in` at `hit`. `None` means it was absorbed.
    ///
    /// The book returns a `bool` and fills in two output parameters. As with
    /// `Hittable::hit`, an `Option` replaces all three.
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord) -> Option<Scatter>;
}

/// A matte material.
#[derive(Clone, Copy, Debug)]
pub struct Lambertian {
    albedo: Color,
}

impl Lambertian {
    pub fn new(albedo: Color) -> Self {
        Self { albedo }
    }
}

impl Material for Lambertian {
    /// Scatters around the normal, with a Lambertian distribution (§9.4, §10.3).
    ///
    /// Beware of the rare case where the scatter direction is almost zero.
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord) -> Option<Scatter> {
        todo!("§10.3: Lambertian::scatter")
    }
}

/// A reflective material.
#[derive(Clone, Copy, Debug)]
pub struct Metal {
    albedo: Color,
    fuzz: f64,
}

impl Metal {
    /// `fuzz` goes from 0 (a perfect mirror) to 1 (very blurry). Ignore it until §10.6.
    pub fn new(albedo: Color, fuzz: f64) -> Self {
        Self {
            albedo,
            fuzz: fuzz.min(1.0),
        }
    }
}

impl Material for Metal {
    /// Reflects the ray (§10.4), then perturbs it according to `fuzz` (§10.6).
    ///
    /// For the fuzz to mean the same for every ray, the reflected direction has to be
    /// normalized first. Absorb rays that end up below the surface.
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord) -> Option<Scatter> {
        todo!("§10.4: Metal::scatter")
    }
}

/// A clear material, such as glass or water.
#[derive(Clone, Copy, Debug)]
pub struct Dielectric {
    /// The refractive index relative to the surrounding medium. For example, 1.5
    /// for glass in air, or 1.0 / 1.5 for an air bubble in glass.
    refraction_index: f64,
}

impl Dielectric {
    pub fn new(refraction_index: f64) -> Self {
        Self { refraction_index }
    }
}

impl Material for Dielectric {
    /// Refracts or reflects the ray. Clear materials absorb nothing.
    ///
    /// - §11.2: always refract. `hit.front_face` tells you whether the ray enters or
    ///   leaves the material, and so which way round the ratio of indices goes.
    /// - §11.3: reflect if Snell's law has no solution.
    /// - §11.4: otherwise reflect at random, with the probability that `reflectance`
    ///   gives.
    fn scatter(&self, ray_in: &Ray, hit: &HitRecord) -> Option<Scatter> {
        todo!("§11.2: Dielectric::scatter")
    }
}
