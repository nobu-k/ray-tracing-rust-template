//! §9 — matte gray spheres. Run this after every section of the chapter, to see how
//! each change affects the image (book images 7 to 12).

use std::io;

use raytracer::*;

fn main() -> io::Result<()> {
    let gray = Lambertian::new(Color::new(0.5, 0.5, 0.5));

    let mut world = HittableList::new();
    world.add(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5, gray));
    world.add(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0, gray));

    let camera = Camera::new(CameraConfig {
        samples_per_pixel: 100,
        max_depth: 50,
        ..Default::default()
    });

    camera.render(&world).save("images/ch09_diffuse.ppm")
}
