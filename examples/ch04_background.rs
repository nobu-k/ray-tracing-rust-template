//! §4.2 — the sky (book image 2).

use std::io;

use raytracer::*;

fn main() -> io::Result<()> {
    let camera = Camera::new(CameraConfig::default());

    camera
        .render(&EmptyWorld)
        .save("images/ch04_background.ppm")
}
