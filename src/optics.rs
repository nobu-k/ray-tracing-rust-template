//! EXERCISES — how light changes direction at a surface.

use crate::vec3::Vec3;

/// Mirrors `v` at a surface with the given unit `normal` (§10.4).
///
/// `v` points *into* the surface, and the result points away from it.
pub fn reflect(v: Vec3, normal: Vec3) -> Vec3 {
    todo!("§10.4: reflect")
}

/// Bends the **unit** vector `uv` according to Snell's law (§11.2).
///
/// `normal` is a unit vector on the side the light comes from, and
/// `etai_over_etat` is the refractive index of the medium the light leaves divided
/// by the index of the medium it enters.
///
/// Compute the parts of the result perpendicular and parallel to the normal
/// separately, then add them. The caller has to check that refraction is possible.
pub fn refract(uv: Vec3, normal: Vec3, etai_over_etat: f64) -> Vec3 {
    todo!("§11.2: refract")
}

/// The fraction of light that glass reflects, by Schlick's approximation (§11.4).
///
/// `cosine` is the cosine of the angle between the incoming light and the normal.
pub fn reflectance(cosine: f64, refraction_index: f64) -> f64 {
    todo!("§11.4: reflectance")
}
