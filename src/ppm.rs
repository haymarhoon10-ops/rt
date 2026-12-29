use std::fs::File;
use std::io::{self, BufWriter, Write};
use crate::color::Color;

/// 2D buffer storing pixel colors for PPM export.
pub struct ImageBuffer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Color>,
}

impl ImageBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![Color::black(); width * height],
        }
    }

    #[inline]
    pub fn set_pixel(&mut self, x: usize, y: usize, color: Color) {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x] = color;
        }
    }

    /// Writes image data in ASCII PPM (P3) format to any writer.
    pub fn write_ppm<W: Write>(&self, writer: &mut W, gamma: bool) -> io::Result<()> {
        let mut buf_writer = BufWriter::new(writer);
        writeln!(buf_writer, "P3")?;
        writeln!(buf_writer, "{} {}", self.width, self.height)?;
        writeln!(buf_writer, "255")?;

        for y in 0..self.height {
            for x in 0..self.width {
                let color = self.pixels[y * self.width + x];
                let (r, g, b) = color.to_rgb255(gamma);
                writeln!(buf_writer, "{} {} {}", r, g, b)?;
            }
        }
        buf_writer.flush()?;
        Ok(())
    }

    /// Saves the image buffer directly to a PPM file path.
    pub fn save_to_file(&self, path: &str, gamma: bool) -> io::Result<()> {
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);
        self.write_ppm(&mut writer, gamma)
    }
}
