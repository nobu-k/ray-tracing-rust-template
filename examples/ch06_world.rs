//! §6.5 — a sphere on the ground, colored by normals (book image 5).

use std::io;

use raytracer::*;

fn main() -> io::Result<()> {
    let gray = Lambertian::new(Color::new(0.5, 0.5, 0.5));

    let mut world = HittableList::new();
    world.add(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5, gray));
    world.add(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0, gray));

    let camera = Camera::new(CameraConfig::default());

    camera.render(&world).save("images/ch06_world.png")
}
