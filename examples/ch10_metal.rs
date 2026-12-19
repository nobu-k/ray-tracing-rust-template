//! §10.5 — metal spheres (book image 13).
//! §10.6 — fuzzy metal spheres (book image 14).

use std::io;

use raytracer::*;

fn main() -> io::Result<()> {
    let ground = Lambertian::new(Color::new(0.8, 0.8, 0.0));
    let center = Lambertian::new(Color::new(0.1, 0.2, 0.5));
    let left = Metal::new(Color::new(0.8, 0.8, 0.8), 0.3);
    let right = Metal::new(Color::new(0.8, 0.6, 0.2), 1.0);

    let mut world = HittableList::new();
    world.add(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0, ground));
    world.add(Sphere::new(Point3::new(0.0, 0.0, -1.2), 0.5, center));
    world.add(Sphere::new(Point3::new(-1.0, 0.0, -1.0), 0.5, left));
    world.add(Sphere::new(Point3::new(1.0, 0.0, -1.0), 0.5, right));

    let camera = Camera::new(CameraConfig {
        samples_per_pixel: 100,
        max_depth: 50,
        ..Default::default()
    });

    camera.render(&world).save("images/ch10_metal.png")
}
