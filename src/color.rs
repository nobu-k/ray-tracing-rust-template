//! Colors, and their conversion to bytes (book §3.1 and §9.5).
//!
//! PROVIDED, except for [`linear_to_gamma`].

use crate::interval::Interval;
use crate::vec3::Vec3;

/// Red, green and blue, each nominally from 0 to 1. Only the name differs from
/// [`Vec3`], so all of its operators work on colors.
pub type Color = Vec3;

/// Converts one linear color component to gamma space (§9.5, "gamma 2").
///
/// This starts out doing nothing, as in the book's earlier chapters. Change it when
/// you get to §9.5; your diffuse spheres will look too dark until then.
///
/// Return 0 for components that are not positive.
pub fn linear_to_gamma(linear: f64) -> f64 {
    // TODO(§9.5)
    linear
}

/// PROVIDED — gamma-corrects a color and converts its components to 0..=255.
///
/// This does the arithmetic of the book's `write_color()`.
pub fn to_rgb8(color: Color) -> [u8; 3] {
    const INTENSITY: Interval = Interval::new(0.0, 0.999);
    [color.x, color.y, color.z].map(|linear| {
        let gamma = linear_to_gamma(linear);
        (256.0 * INTENSITY.clamp(gamma)) as u8
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn out_of_range_components_are_clamped() {
        assert_eq!(to_rgb8(Color::new(-1.0, 0.0, 7.0)), [0, 0, 255]);
    }
}
