//! §4.2 — `Camera::new`, `Camera::get_ray` and the sky in `Camera::ray_color`.

mod common;

use common::*;
use raytracer::*;

#[test]
fn rays_start_at_the_camera_center() {
    let camera = Camera::new(CameraConfig::default());
    assert_vec_near(
        camera.get_ray(7, 3).origin,
        Point3::ZERO,
        1e-9,
        "ray origin",
    );
}

#[test]
fn rays_go_through_their_pixels() {
    let camera = Camera::new(CameraConfig::default());
    let pixel_size = 2.0 / 225.0;
    let viewport_width = 400.0 * pixel_size;

    for (i, j) in [
        (0, 0),
        (399, 0),
        (0, 224),
        (399, 224),
        (200, 112),
        (31, 180),
    ] {
        let direction = camera.get_ray(i, j).direction;
        assert!(
            direction.z < 0.0,
            "the camera looks along -z, but got {direction}"
        );

        // Where the ray crosses the plane z = -1.
        let actual = direction / -direction.z;
        let expected = Vec3::new(
            -viewport_width / 2.0 + (f64::from(i) + 0.5) * pixel_size,
            1.0 - (f64::from(j) + 0.5) * pixel_size,
            -1.0,
        );
        // From §8.2 on, a ray may be up to half a pixel off.
        let tolerance = 0.5 * pixel_size + 1e-9;
        let what = format!("pixel ({i}, {j}) at z = -1");
        assert_near(actual.x, expected.x, tolerance, &format!("x of {what}"));
        assert_near(actual.y, expected.y, tolerance, &format!("y of {what}"));
    }
}

#[test]
fn the_sky_blends_from_white_to_blue() {
    let sky = |direction| Camera::ray_color(&Ray::new(Point3::ZERO, direction), 10, &EmptyWorld);

    let white = Color::new(1.0, 1.0, 1.0);
    let blue = Color::new(0.5, 0.7, 1.0);
    // The lengths differ on purpose: only the direction should matter.
    assert_vec_near(sky(Vec3::new(0.0, 10.0, 0.0)), blue, 1e-9, "straight up");
    assert_vec_near(sky(Vec3::new(0.0, -0.1, 0.0)), white, 1e-9, "straight down");
    assert_vec_near(
        sky(Vec3::new(3.0, 0.0, -4.0)),
        (white + blue) / 2.0,
        1e-9,
        "horizon",
    );
}
