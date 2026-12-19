//! §9 — random directions, diffuse bounces in `Camera::ray_color`, and gamma.

mod common;

use common::*;
use raytracer::color::linear_to_gamma;
use raytracer::sampling::{random_on_hemisphere, random_unit_vector};
use raytracer::*;

#[test]
fn s9_1_random_unit_vectors_are_spread_evenly() {
    const N: u32 = 100_000;
    for _ in 0..1000 {
        assert_near(random_unit_vector().length(), 1.0, 1e-9, "length");
    }

    let mean = average(N, random_unit_vector);
    assert_vec_near(mean, Vec3::ZERO, 0.02, "average of all directions");

    // On a sphere, the average of x^4 is 1/5. It is smaller if you normalize points
    // from the whole cube, because too many of those lie towards the corners.
    let fourth_powers = average(N, || {
        let v = random_unit_vector();
        v * v * v * v
    });
    let expected = Vec3::new(0.2, 0.2, 0.2);
    assert_vec_near(
        fourth_powers,
        expected,
        0.008,
        "average of the fourth powers",
    );
}

#[test]
fn s9_1_hemisphere_vectors_are_on_the_side_of_the_normal() {
    let normal = Vec3::new(2.0, -1.0, 2.0) / 3.0;
    for _ in 0..1000 {
        let v = random_on_hemisphere(normal);
        assert_near(v.length(), 1.0, 1e-9, "length");
        assert!(v.dot(normal) >= 0.0, "{v} is on the wrong side of {normal}");
    }
}

#[test]
fn s9_2_no_light_is_left_at_depth_zero() {
    let up = Ray::new(Point3::ZERO, Vec3::new(0.0, 1.0, 0.0));
    let color = Camera::ray_color(&up, 0, &EmptyWorld);
    assert_eq!(color, Color::ZERO);
}

#[test]
fn s9_3_hits_at_the_ray_origin_are_ignored() {
    /// Checks the range of `t` that it is asked about.
    struct Probe;

    impl Hittable for Probe {
        fn hit(&self, _ray: &Ray, ray_t: Interval) -> Option<HitRecord<'_>> {
            assert!(!ray_t.surrounds(1e-9), "t = 1e-9 causes shadow acne");
            assert!(ray_t.surrounds(0.01), "t = 0.01 should still be a hit");
            assert!(ray_t.surrounds(1e9), "far objects should still be visible");
            None
        }
    }

    Camera::ray_color(&Ray::new(Point3::ZERO, Vec3::ONE), 10, &Probe);
}

#[test]
fn s9_4_diffuse_bounces_are_lambertian() {
    // Look straight down at the top of a gray sphere. Every bounce ends in the sky.
    let sphere = Sphere::new(Point3::ZERO, 1.0, gray());
    let ray = Ray::new(Point3::new(0.0, 3.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
    let color = average(50_000, || Camera::ray_color(&ray, 10, &sphere));

    // Lambertian light goes up by 2/3 on average. (For a uniform distribution it
    // would be 1/2, and the result would be (0.3125, 0.3875, 0.5).)
    let expected = Color::new(7.0 / 24.0, 3.0 / 8.0, 1.0 / 2.0);
    assert_vec_near(color, expected, 0.006, "average color of the sphere");
}

#[test]
fn s9_5_gamma_is_a_square_root() {
    assert_near(linear_to_gamma(0.25), 0.5, 1e-9, "gamma of 0.25");
    assert_near(linear_to_gamma(1.0), 1.0, 1e-9, "gamma of 1");
    assert_eq!(linear_to_gamma(0.0), 0.0);
    assert_eq!(linear_to_gamma(-0.1), 0.0);
}
