//! §6 — normals, the valid range of `t`, and `HittableList::hit`.

mod common;

use common::*;
use raytracer::*;

const FORWARD: Interval = Interval::new(0.0, f64::INFINITY);

#[test]
fn normals_are_unit_vectors_that_point_outwards() {
    let center = Point3::new(1.0, 2.0, -5.0);
    let sphere = Sphere::new(center, 2.0, gray());
    let ray = Ray::new(Point3::ZERO, Vec3::new(0.2, 0.3, -1.0));

    let hit = sphere.hit(&ray, FORWARD).expect("the ray should hit");
    assert_near(hit.normal.length(), 1.0, 1e-9, "length of the normal");
    assert_vec_near(
        center + 2.0 * hit.normal,
        hit.point,
        1e-9,
        "center + radius * normal",
    );
    assert!(hit.front_face);
}

#[test]
fn spheres_behind_the_ray_are_not_hit() {
    let sphere = Sphere::new(Point3::new(0.0, 0.0, 5.0), 1.0, gray());
    let ray = Ray::new(Point3::ZERO, Vec3::new(0.0, 0.0, -1.0));
    assert!(sphere.hit(&ray, FORWARD).is_none());
}

#[test]
fn spheres_respect_the_valid_range() {
    // This ray enters the sphere at t = 4 and leaves it at t = 6.
    let sphere = Sphere::new(Point3::new(0.0, 0.0, -5.0), 1.0, gray());
    let ray = Ray::new(Point3::ZERO, Vec3::new(0.0, 0.0, -1.0));
    let t = |min, max| sphere.hit(&ray, Interval::new(min, max)).map(|hit| hit.t);

    assert_eq!(t(0.0, 10.0), Some(4.0));
    assert_eq!(t(4.5, 10.0), Some(6.0), "the far side is in range");
    assert_eq!(t(0.0, 3.0), None, "both hits are too far away");
    assert_eq!(t(4.5, 5.5), None, "both hits are outside of the range");
    assert_eq!(t(7.0, 10.0), None, "both hits are too close");
}

#[test]
fn normals_are_flipped_for_rays_from_inside() {
    let sphere = Sphere::new(Point3::ZERO, 1.0, gray());
    let ray = Ray::new(Point3::ZERO, Vec3::new(0.0, 0.0, -1.0));

    let hit = sphere.hit(&ray, FORWARD).expect("the ray should hit");
    assert!(!hit.front_face, "the ray hits the inside of the sphere");
    assert_vec_near(hit.normal, Vec3::new(0.0, 0.0, 1.0), 1e-9, "normal");
}

#[test]
fn a_list_returns_the_closest_hit_in_any_order() {
    let ray = Ray::new(Point3::ZERO, Vec3::new(0.0, 0.0, -1.0));

    for distances in [[2.0, 5.0, 9.0], [9.0, 5.0, 2.0], [5.0, 2.0, 9.0]] {
        let mut world = HittableList::new();
        for distance in distances {
            world.add(Sphere::new(Point3::new(0.0, 0.0, -distance), 1.0, gray()));
        }

        let hit = world.hit(&ray, FORWARD).expect("the ray should hit");
        assert_near(hit.t, 1.0, 1e-9, "t of the closest hit");

        let hit = world
            .hit(&ray, Interval::new(3.5, 100.0))
            .expect("the ray should hit");
        assert_near(hit.t, 4.0, 1e-9, "t of the closest hit beyond 3.5");
    }
}

#[test]
fn an_empty_list_is_never_hit() {
    let ray = Ray::new(Point3::ZERO, Vec3::new(0.0, 0.0, -1.0));
    assert!(HittableList::new().hit(&ray, FORWARD).is_none());
}
