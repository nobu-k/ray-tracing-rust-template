//! §5.1 — `Sphere::hit`: does the ray hit, and where?

mod common;

use common::*;
use raytracer::*;

const FORWARD: Interval = Interval::new(0.0, f64::INFINITY);

#[test]
fn a_ray_through_the_center_hits_the_near_side() {
    let sphere = Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5, gray());
    let ray = Ray::new(Point3::ZERO, Vec3::new(0.0, 0.0, -1.0));

    let hit = sphere.hit(&ray, FORWARD).expect("the ray should hit");
    assert_near(hit.t, 0.5, 1e-9, "t");
    assert_vec_near(hit.point, Point3::new(0.0, 0.0, -0.5), 1e-9, "hit point");
}

#[test]
fn the_direction_does_not_have_to_be_a_unit_vector() {
    let sphere = Sphere::new(Point3::new(3.0, 0.0, 0.0), 1.0, gray());
    let ray = Ray::new(Point3::ZERO, Vec3::new(4.0, 0.0, 0.0));

    let hit = sphere.hit(&ray, FORWARD).expect("the ray should hit");
    assert_near(hit.t, 0.5, 1e-9, "t");
    assert_vec_near(hit.point, Point3::new(2.0, 0.0, 0.0), 1e-9, "hit point");
}

#[test]
fn a_ray_that_passes_by_misses() {
    let sphere = Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5, gray());
    let direction = Vec3::new(0.0, 0.0, -1.0);

    let just_inside = Ray::new(Point3::new(0.0, 0.499, 0.0), direction);
    let just_outside = Ray::new(Point3::new(0.0, 0.501, 0.0), direction);
    assert!(sphere.hit(&just_inside, FORWARD).is_some());
    assert!(sphere.hit(&just_outside, FORWARD).is_none());
}
