//! PROVIDED — storing pixels and writing them to a PNG file (book §2).
//!
//! The book writes PPM files, which are simpler to produce. PNG files are smaller, and
//! every image viewer can open them.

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

    /// Writes the image to a `.png` file, creating missing folders along the way.
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut out = BufWriter::new(File::create(path)?);
        self.write_png(&mut out)?;
        out.flush()?;
        eprintln!("Saved {}", path.display());
        Ok(())
    }

    /// Writes the image in the PNG format, with 8 bits per color component.
    pub fn write_png(&self, out: impl Write) -> io::Result<()> {
        let bytes: Vec<u8> = self.pixels.iter().copied().flat_map(to_rgb8).collect();

        let mut encoder = png::Encoder::new(out, self.width, self.height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&bytes)?;
        writer.finish()?;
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
    use std::io::Cursor;

    use super::*;

    #[test]
    fn png_stores_pixels_row_by_row_from_the_top_left() {
        // Only full or no intensity, because gamma correction does not change those.
        let mut image = Image::new(3, 2);
        image.set(2, 0, Color::new(1.0, 1.0, 1.0));
        image.set(0, 1, Color::new(0.0, 0.0, 1.0));

        let mut file = Vec::new();
        image.write_png(&mut file).unwrap();

        let mut reader = png::Decoder::new(Cursor::new(file)).read_info().unwrap();
        let mut bytes = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut bytes).unwrap();
        assert_eq!((info.width, info.height), (3, 2));
        assert_eq!(info.color_type, png::ColorType::Rgb);
        let top = [0, 0, 0, 0, 0, 0, 255, 255, 255];
        let bottom = [0, 0, 255, 0, 0, 0, 0, 0, 0];
        assert_eq!(bytes, [top, bottom].concat());
    }
}
