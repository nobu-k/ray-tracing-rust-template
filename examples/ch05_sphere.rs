//! §5.2 — a red sphere (book image 3).
//! §6.1 — the same sphere, colored by its normals (book image 4).

use std::io;

use raytracer::*;

fn main() -> io::Result<()> {
    let gray = Lambertian::new(Color::new(0.5, 0.5, 0.5));
    let sphere = Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5, gray);

    let camera = Camera::new(CameraConfig::default());

    camera.render(&sphere).save("images/ch05_sphere.ppm")
}
