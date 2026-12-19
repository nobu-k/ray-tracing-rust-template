//! PROVIDED — storing pixels and writing them to a PPM file (book §2).

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;

use crate::color::{Color, to_rgb8};

/// A grid of pixels. `(0, 0)` is the **top left** corner, and `y` grows downwards.
///
/// Pixels hold linear colors. Gamma correction and the conversion to bytes happen
/// only when the image is written.
#[derive(Clone, Debug)]
pub struct Image {
    width: u32,
    height: u32,
    pixels: Vec<Color>,
}

impl Image {
    /// Creates a black image.
    pub fn new(width: u32, height: u32) -> Self {
        let pixels = vec![Color::ZERO; width as usize * height as usize];
        Self {
            width,
            height,
            pixels,
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn get(&self, x: u32, y: u32) -> Color {
        self.pixels[self.index(x, y)]
    }

    pub fn set(&mut self, x: u32, y: u32, color: Color) {
        let index = self.index(x, y);
        self.pixels[index] = color;
    }

    /// Writes the image to a `.ppm` file, creating missing folders along the way.
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut out = BufWriter::new(File::create(path)?);
        self.write_ppm(&mut out)?;
        out.flush()?;
        eprintln!("Saved {}", path.display());
        Ok(())
    }

    /// Writes the image in the plain-text PPM format.
    pub fn write_ppm(&self, out: &mut impl Write) -> io::Result<()> {
        writeln!(out, "P3\n{} {}\n255", self.width, self.height)?;
        for &pixel in &self.pixels {
            let [r, g, b] = to_rgb8(pixel);
            writeln!(out, "{r} {g} {b}")?;
        }
        Ok(())
    }

    fn index(&self, x: u32, y: u32) -> usize {
        assert!(
            x < self.width && y < self.height,
            "pixel ({x}, {y}) is outside the {}x{} image",
            self.width,
            self.height
        );
        y as usize * self.width as usize + x as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ppm_lists_pixels_row_by_row_from_the_top_left() {
        // Pure black and white, because they look the same before and after gamma.
        let mut image = Image::new(2, 2);
        image.set(1, 0, Color::new(1.0, 1.0, 1.0));
        image.set(0, 1, Color::new(0.0, 0.0, 1.0));

        let mut out = Vec::new();
        image.write_ppm(&mut out).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "P3\n2 2\n255\n0 0 0\n255 255 255\n0 0 255\n0 0 0\n"
        );
    }
}
