//! §13.2 — `random_in_unit_disk`, and rays that start on the defocus disk.

mod common;

use common::*;
use raytracer::sampling::random_in_unit_disk;
use raytracer::*;

/// Looks along -z from a distance of 5, with the focus plane at z = 0.
fn config(defocus_angle: f64) -> CameraConfig {
    CameraConfig {
        aspect_ratio: 1.0,
        image_width: 101,
        vfov: 40.0,
        lookfrom: Point3::new(0.0, 0.0, 5.0),
        lookat: Point3::ZERO,
        defocus_angle,
        focus_dist: 5.0,
        ..Default::default()
    }
}

#[test]
fn points_in_the_unit_disk_are_spread_evenly() {
    for _ in 0..1000 {
        let p = random_in_unit_disk();
        assert_eq!(p.z, 0.0);
        assert!(p.length() <= 1.0, "{p} is outside of the unit disk");
    }

    const N: u32 = 100_000;
    let mean = average(N, random_in_unit_disk);
    assert_vec_near(mean, Vec3::ZERO, 0.02, "average point");
    let squares = average(N, || {
        let p = random_in_unit_disk();
        p * p
    });
    assert_vec_near(
        squares,
        Vec3::new(0.25, 0.25, 0.0),
        0.01,
        "average of the squares",
    );
}

#[test]
fn rays_start_all_over_the_defocus_disk() {
    let camera = Camera::new(config(20.0));
    let radius = 5.0 * 10_f64.to_radians().tan();

    let mut largest: f64 = 0.0;
    for _ in 0..5000 {
        let offset = camera.get_ray(10, 20).origin - Point3::new(0.0, 0.0, 5.0);
        assert_near(offset.z, 0.0, 1e-9, "the disk is perpendicular to the view");
        largest = largest.max(offset.length());
    }
    assert_near(largest, radius, 0.02 * radius, "radius of the defocus disk");
}

#[test]
fn rays_of_a_pixel_meet_at_the_focus_plane() {
    let camera = Camera::new(config(20.0));
    let viewport_size = 2.0 * 5.0 * 20_f64.to_radians().tan();
    let pixel_size = viewport_size / 101.0;

    for (i, j) in [(0, 0), (50, 50), (90, 15)] {
        let x = (f64::from(i) + 0.5) * pixel_size - viewport_size / 2.0;
        let y = viewport_size / 2.0 - (f64::from(j) + 0.5) * pixel_size;
        for _ in 0..1000 {
            let ray = camera.get_ray(i, j);
            let focus = ray.at(-ray.origin.z / ray.direction.z);
            let tolerance = 0.5 * pixel_size + 1e-9;
            assert_near(
                focus.x,
                x,
                tolerance,
                &format!("x of pixel ({i}, {j}) in focus"),
            );
            assert_near(
                focus.y,
                y,
                tolerance,
                &format!("y of pixel ({i}, {j}) in focus"),
            );
        }
    }
}

#[test]
fn without_a_defocus_angle_all_rays_start_at_the_center() {
    let camera = Camera::new(config(0.0));
    for _ in 0..100 {
        let origin = camera.get_ray(10, 20).origin;
        assert_vec_near(origin, Point3::new(0.0, 0.0, 5.0), 1e-9, "ray origin");
    }
}
