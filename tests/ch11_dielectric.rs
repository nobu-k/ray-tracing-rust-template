//! §11 — `refract`, `reflectance` and `Dielectric`.

mod common;

use common::*;
use raytracer::optics::{reflectance, refract};
use raytracer::*;

const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// A unit vector that goes down, at the given angle to the vertical.
fn downwards(degrees: f64) -> Vec3 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Vec3::new(sin, -cos, 0.0)
}

/// The fraction of rays that go through glass instead of being reflected.
fn refracted_fraction(direction: Vec3, outward_normal: Vec3) -> f64 {
    const N: u32 = 20_000;
    let glass = Dielectric::new(1.5);
    let ray = Ray::new(Point3::ZERO - direction, direction);
    let hit = HitRecord::new(&ray, 1.0, outward_normal, &glass);

    let refracted = (0..N)
        .filter(|_| {
            let scatter = glass.scatter(&ray, &hit).expect("glass absorbs nothing");
            assert_eq!(scatter.attenuation, Color::new(1.0, 1.0, 1.0));
            assert_vec_near(scatter.ray.origin, hit.point, 1e-9, "origin");
            scatter.ray.direction.dot(direction) > 0.0 && scatter.ray.direction.y < 0.0
        })
        .count();
    refracted as f64 / f64::from(N)
}

#[test]
fn s11_2_refraction_follows_snells_law() {
    assert_vec_near(refract(-UP, UP, 1.0 / 1.5), -UP, 1e-9, "head-on ray");

    for (degrees, ratio) in [(45.0, 1.0 / 1.5), (80.0, 1.0 / 1.5), (30.0, 1.5)] {
        let refracted = refract(downwards(degrees), UP, ratio);
        let sin = ratio * degrees.to_radians().sin();
        let expected = Vec3::new(sin, -(1.0 - sin * sin).sqrt(), 0.0);
        let what = format!("ray at {degrees} degrees, with ratio {ratio}");
        assert_vec_near(refracted, expected, 1e-9, &what);
    }
}

#[test]
fn s11_2_glass_bends_light_towards_the_normal_on_entry_and_away_on_exit() {
    let glass = Dielectric::new(1.5);
    let sin_in = 30_f64.to_radians().sin();

    // The length of 2 is on purpose: `refract` wants a unit vector.
    let direction = 2.0 * downwards(30.0);
    let ray = Ray::new(Point3::ZERO - direction, direction);
    for (outward_normal, sin_out) in [(UP, sin_in / 1.5), (-UP, sin_in * 1.5)] {
        let hit = HitRecord::new(&ray, 1.0, outward_normal, &glass);
        // A few rays are reflected from §11.4 on, so look for a refracted one.
        let refracted = (0..1000)
            .filter_map(|_| glass.scatter(&ray, &hit))
            .map(|scatter| scatter.ray.direction.unit_vector())
            .find(|direction| direction.y < 0.0)
            .expect("most rays should be refracted");
        assert_near(refracted.x, sin_out, 1e-9, "sine of the refracted angle");
    }
}

#[test]
fn s11_3_steep_rays_cannot_leave_glass() {
    // The critical angle of glass is about 41.8 degrees.
    let fraction = refracted_fraction(downwards(45.0), -UP);
    assert_eq!(fraction, 0.0, "total internal reflection");
}

#[test]
fn s11_4_schlick_approximation() {
    assert_near(reflectance(1.0, 1.5), 0.04, 1e-9, "head-on");
    assert_near(
        reflectance(1.0, 1.0 / 1.5),
        0.04,
        1e-9,
        "head-on, from inside",
    );
    assert_near(reflectance(0.0, 1.5), 1.0, 1e-9, "grazing");
    assert_near(reflectance(0.5, 1.5), 0.07, 1e-9, "at 60 degrees");
}

#[test]
fn s11_4_glass_reflects_some_of_the_light() {
    let head_on = refracted_fraction(downwards(0.0), UP);
    assert_near(head_on, 0.96, 0.01, "fraction refracted head-on");

    let at_60_degrees = refracted_fraction(downwards(60.0), UP);
    assert_near(
        at_60_degrees,
        0.93,
        0.015,
        "fraction refracted at 60 degrees",
    );
}
