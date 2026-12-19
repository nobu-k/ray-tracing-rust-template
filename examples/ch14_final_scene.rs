//! §14.1 — the cover of the book (book image 23).

use std::io;

use raytracer::*;

// The book renders with a width of 1200 and 500 samples, which takes 90 times as
// long as these preview settings.
const IMAGE_WIDTH: u32 = 400;
const SAMPLES_PER_PIXEL: u32 = 50;

fn main() -> io::Result<()> {
    let mut world = HittableList::new();

    let ground = Lambertian::new(Color::new(0.5, 0.5, 0.5));
    world.add(Sphere::new(Point3::new(0.0, -1000.0, 0.0), 1000.0, ground));

    for a in -11..11 {
        for b in -11..11 {
            let center = Point3::new(
                f64::from(a) + 0.9 * random_f64(),
                0.2,
                f64::from(b) + 0.9 * random_f64(),
            );
            // Leave some space around the large metal sphere.
            if (center - Point3::new(4.0, 0.2, 0.0)).length() <= 0.9 {
                continue;
            }

            let choose_material = random_f64();
            if choose_material < 0.8 {
                let albedo = Color::random() * Color::random();
                world.add(Sphere::new(center, 0.2, Lambertian::new(albedo)));
            } else if choose_material < 0.95 {
                let albedo = Color::random_range(0.5, 1.0);
                let fuzz = random_f64_range(0.0, 0.5);
                world.add(Sphere::new(center, 0.2, Metal::new(albedo, fuzz)));
            } else {
                world.add(Sphere::new(center, 0.2, Dielectric::new(1.5)));
            }
        }
    }

    let glass = Dielectric::new(1.5);
    let brown = Lambertian::new(Color::new(0.4, 0.2, 0.1));
    let metal = Metal::new(Color::new(0.7, 0.6, 0.5), 0.0);
    world.add(Sphere::new(Point3::new(0.0, 1.0, 0.0), 1.0, glass));
    world.add(Sphere::new(Point3::new(-4.0, 1.0, 0.0), 1.0, brown));
    world.add(Sphere::new(Point3::new(4.0, 1.0, 0.0), 1.0, metal));

    let camera = Camera::new(CameraConfig {
        aspect_ratio: 16.0 / 9.0,
        image_width: IMAGE_WIDTH,
        samples_per_pixel: SAMPLES_PER_PIXEL,
        max_depth: 50,
        vfov: 20.0,
        lookfrom: Point3::new(13.0, 2.0, 3.0),
        lookat: Point3::ZERO,
        vup: Vec3::new(0.0, 1.0, 0.0),
        defocus_angle: 0.6,
        focus_dist: 10.0,
    });

    camera.render(&world).save("images/ch14_final_scene.ppm")
}
