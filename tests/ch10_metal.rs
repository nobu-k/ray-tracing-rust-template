//! §10 — materials in `Camera::ray_color`, `Lambertian`, `reflect` and `Metal`.

mod common;

use common::*;
use raytracer::optics::reflect;
use raytracer::*;

const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// A ray that hits the top of the unit sphere, and the record of that hit.
fn hit_from_above(direction: Vec3, material: &dyn Material) -> (Ray, HitRecord<'_>) {
    let ray = Ray::new(UP - direction, direction);
    let hit = HitRecord::new(&ray, 1.0, UP, material);
    (ray, hit)
}

#[test]
fn s10_3_lambertian_scatters_away_from_the_surface() {
    let albedo = Color::new(0.1, 0.2, 0.5);
    let material = Lambertian::new(albedo);
    let (ray, hit) = hit_from_above(Vec3::new(1.0, -1.0, 0.0), &material);

    for _ in 0..1000 {
        let scatter = material.scatter(&ray, &hit).expect("should always scatter");
        assert_eq!(scatter.attenuation, albedo);
        assert_vec_near(
            scatter.ray.origin,
            hit.point,
            1e-9,
            "origin of the scattered ray",
        );
        assert!(
            scatter.ray.direction.dot(UP) >= 0.0,
            "scattered into the surface"
        );
    }
}

#[test]
fn s10_3_ray_color_asks_the_material() {
    /// Sends all light straight up.
    #[derive(Debug)]
    struct Upwards;

    impl Material for Upwards {
        fn scatter(&self, _ray_in: &Ray, hit: &HitRecord) -> Option<Scatter> {
            Some(Scatter {
                attenuation: Color::new(0.2, 0.5, 0.8),
                ray: Ray::new(hit.point, UP),
            })
        }
    }

    /// Absorbs all light.
    #[derive(Debug)]
    struct Black;

    impl Material for Black {
        fn scatter(&self, _ray_in: &Ray, _hit: &HitRecord) -> Option<Scatter> {
            None
        }
    }

    let ray = Ray::new(Point3::new(0.0, 3.0, 0.0), -UP);

    let sphere = Sphere::new(Point3::ZERO, 1.0, Upwards);
    let expected = Color::new(0.2, 0.5, 0.8) * Color::new(0.5, 0.7, 1.0);
    let color = Camera::ray_color(&ray, 10, &sphere);
    assert_vec_near(color, expected, 1e-9, "attenuation * sky");

    let sphere = Sphere::new(Point3::ZERO, 1.0, Black);
    let color = Camera::ray_color(&ray, 10, &sphere);
    assert_vec_near(color, Color::ZERO, 1e-9, "absorbed light");
}

#[test]
fn s10_4_reflect_mirrors_at_the_surface() {
    let v = Vec3::new(1.0, -2.0, 3.0);
    assert_vec_near(reflect(v, UP), Vec3::new(1.0, 2.0, 3.0), 1e-9, "reflection");
}

#[test]
fn s10_4_metal_without_fuzz_is_a_mirror() {
    let albedo = Color::new(0.8, 0.6, 0.2);
    let material = Metal::new(albedo, 0.0);
    let (ray, hit) = hit_from_above(Vec3::new(3.0, -4.0, 0.0), &material);

    let scatter = material.scatter(&ray, &hit).expect("should reflect");
    assert_eq!(scatter.attenuation, albedo);
    assert_vec_near(
        scatter.ray.origin,
        hit.point,
        1e-9,
        "origin of the reflected ray",
    );
    let direction = scatter.ray.direction.unit_vector();
    assert_vec_near(
        direction,
        Vec3::new(0.6, 0.8, 0.0),
        1e-9,
        "reflected direction",
    );
}

#[test]
fn s10_6_fuzz_does_not_depend_on_the_length_of_the_ray() {
    let material = Metal::new(Color::ONE, 0.5);
    let mirrored = Vec3::new(0.6, 0.8, 0.0);

    for length in [0.01, 1.0, 100.0] {
        let (ray, hit) = hit_from_above(length * Vec3::new(0.6, -0.8, 0.0), &material);
        let largest_angle = (0..5000)
            .filter_map(|_| material.scatter(&ray, &hit))
            .map(|scatter| scatter.ray.direction.unit_vector().dot(mirrored).acos())
            .fold(0.0, f64::max);
        // The fuzz sphere has radius 0.5 at distance 1, so it spans asin(0.5).
        let what = format!("largest deviation in degrees, for a ray of length {length}");
        assert_near(largest_angle.to_degrees(), 30.0, 1.0, &what);
    }
}

#[test]
fn s10_6_fuzzy_rays_below_the_surface_are_absorbed() {
    let material = Metal::new(Color::ONE, 1.0);
    let (ray, hit) = hit_from_above(Vec3::new(1.0, -0.01, 0.0), &material);

    let scattered: Vec<Scatter> = (0..1000)
        .filter_map(|_| material.scatter(&ray, &hit))
        .collect();
    assert!(scattered.iter().all(|s| s.ray.direction.dot(UP) > 0.0));
    // At such a shallow angle, fuzz pushes about half of the rays below the surface.
    assert!(
        (350..650).contains(&scattered.len()),
        "{} of 1000 left",
        scattered.len()
    );
}
