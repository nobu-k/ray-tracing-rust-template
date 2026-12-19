//! §12 — field of view and orientation in `Camera::new`.

mod common;

use common::*;
use raytracer::*;

/// The unit direction of the ray through a pixel. The images below are large, so it
/// does not matter much where in the pixel the ray goes.
fn direction(config: CameraConfig, i: u32, j: u32) -> Vec3 {
    Camera::new(config).get_ray(i, j).direction.unit_vector()
}

#[test]
fn s12_1_vfov_is_the_vertical_field_of_view() {
    let forward = Vec3::new(0.0, 0.0, -1.0);
    for vfov in [20.0, 90.0, 120.0] {
        let config = CameraConfig {
            aspect_ratio: 2.0,
            image_width: 2002,
            vfov,
            ..Default::default()
        };

        let top = direction(config, 1001, 0);
        let angle = top.dot(forward).acos().to_degrees();
        assert_near(angle, vfov / 2.0, 0.2, "angle of the top edge");

        let right = direction(config, 2001, 500);
        let expected = 2.0 * (vfov / 2.0).to_radians().tan();
        assert_near(
            right.x / -right.z,
            expected,
            0.01,
            "slope of the right edge",
        );
    }
}

#[test]
fn s12_2_the_camera_looks_at_its_target() {
    let config = CameraConfig {
        aspect_ratio: 1.0,
        image_width: 1001,
        vfov: 20.0,
        lookfrom: Point3::new(-2.0, 2.0, 1.0),
        lookat: Point3::new(0.0, 0.0, -1.0),
        ..Default::default()
    };
    let origin = Camera::new(config).get_ray(500, 500).origin;
    assert_vec_near(origin, config.lookfrom, 1e-9, "ray origin");

    let expected = (config.lookat - config.lookfrom).unit_vector();
    assert_vec_near(
        direction(config, 500, 500),
        expected,
        0.001,
        "center of the image",
    );
}

#[test]
fn s12_2_vup_decides_which_way_is_up() {
    // Look along -x, with two different ideas of what "up" means.
    let y = Vec3::new(0.0, 1.0, 0.0);
    let z = Vec3::new(0.0, 0.0, 1.0);
    for (vup, right) in [(y, -z), (z, y)] {
        let config = CameraConfig {
            aspect_ratio: 1.0,
            image_width: 1001,
            lookfrom: Point3::new(5.0, 0.0, 0.0),
            lookat: Point3::ZERO,
            vup,
            ..Default::default()
        };
        let forward = Vec3::new(-1.0, 0.0, 0.0);

        let top = direction(config, 500, 0);
        assert_vec_near(
            top,
            (forward + vup).unit_vector(),
            0.002,
            "top of the image",
        );
        let side = direction(config, 1000, 500);
        assert_vec_near(
            side,
            (forward + right).unit_vector(),
            0.002,
            "right of the image",
        );
    }
}
