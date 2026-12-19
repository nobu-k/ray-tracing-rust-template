//! §8.2 — random rays in `Camera::get_ray`, and their average in
//! `Camera::pixel_color`.

mod common;

use common::*;
use raytracer::*;

#[test]
fn rays_cover_the_whole_pixel() {
    let camera = Camera::new(CameraConfig {
        aspect_ratio: 1.0,
        image_width: 10,
        ..Default::default()
    });
    // The viewport is 2 x 2 at distance 1, so every pixel is 0.2 wide.
    let offsets: Vec<Vec3> = (0..2000)
        .map(|_| {
            let direction = camera.get_ray(3, 4).direction;
            let center = Vec3::new(-0.3, 0.1, -1.0);
            (direction / -direction.z - center) / 0.2
        })
        .collect();

    for (axis, values) in [
        ("x", offsets.iter().map(|o| o.x).collect::<Vec<f64>>()),
        ("y", offsets.iter().map(|o| o.y).collect::<Vec<f64>>()),
    ] {
        let min = values.iter().copied().fold(f64::INFINITY, f64::min);
        let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        // In units of pixels, the offsets should go from -0.5 to 0.5.
        assert_near(min, -0.5, 0.05, &format!("smallest offset in {axis}"));
        assert_near(max, 0.5, 0.05, &format!("largest offset in {axis}"));
    }
}

#[test]
fn a_pixel_is_the_average_of_its_samples() {
    // A single pixel that sees the sky above and below the horizon equally.
    let camera = Camera::new(CameraConfig {
        aspect_ratio: 1.0,
        image_width: 1,
        samples_per_pixel: 1000,
        ..Default::default()
    });
    let expected = Color::new(0.75, 0.85, 1.0);
    for _ in 0..20 {
        let actual = camera.pixel_color(0, 0, &EmptyWorld);
        assert_vec_near(actual, expected, 0.03, "average color of the sky");
    }
}
