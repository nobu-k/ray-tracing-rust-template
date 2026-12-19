//! Your playground. Run it with `cargo run`.
//!
//! It starts out as the book's first image (§2.2), which needs none of the
//! exercises. If you can open `images/main.ppm` and see a colorful gradient, your
//! setup works. The scenes for the other chapters are in `examples/`.

use std::io;

use raytracer::*;

fn main() -> io::Result<()> {
    let mut image = Image::new(256, 256);

    for j in 0..image.height() {
        for i in 0..image.width() {
            let red = f64::from(i) / f64::from(image.width() - 1);
            let green = f64::from(j) / f64::from(image.height() - 1);
            image.set(i, j, Color::new(red, green, 0.0));
        }
    }

    image.save("images/main.ppm")
}
