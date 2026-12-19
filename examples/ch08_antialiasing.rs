//! §8.2 — the previous scene with smooth edges (book image 6).

use std::io;

use raytracer::*;

fn main() -> io::Result<()> {
    let gray = Lambertian::new(Color::new(0.5, 0.5, 0.5));

    let mut world = HittableList::new();
    world.add(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5, gray));
    world.add(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0, gray));

    let camera = Camera::new(CameraConfig {
        samples_per_pixel: 100,
        ..Default::default()
    });

    camera.render(&world).save("images/ch08_antialiasing.png")
}
