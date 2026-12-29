use std::ops::{Add, AddAssign, Mul};

/// RGB Color with values typically in the range [0.0, 1.0].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

impl Color {
    #[inline]
    pub const fn new(r: f64, g: f64, b: f64) -> Self {
        Self { r, g, b }
    }

    #[inline]
    pub const fn black() -> Self {
        Self { r: 0.0, g: 0.0, b: 0.0 }
    }

    #[inline]
    pub const fn white() -> Self {
        Self { r: 1.0, g: 1.0, b: 1.0 }
    }

    #[inline]
    pub fn clamp(&self, min: f64, max: f64) -> Self {
        Self {
            r: self.r.clamp(min, max),
            g: self.g.clamp(min, max),
            b: self.b.clamp(min, max),
        }
    }

    /// Converts color from [0.0, 1.0] to 8-bit [0, 255] with optional gamma correction.
    #[inline]
    pub fn to_rgb255(&self, gamma: bool) -> (u8, u8, u8) {
        let (r, g, b) = if gamma {
            (
                self.r.max(0.0).sqrt(),
                self.g.max(0.0).sqrt(),
                self.b.max(0.0).sqrt(),
            )
        } else {
            (
                self.r.max(0.0),
                self.g.max(0.0),
                self.b.max(0.0),
            )
        };

        let ir = (255.999 * r.clamp(0.0, 1.0)) as u8;
        let ig = (255.999 * g.clamp(0.0, 1.0)) as u8;
        let ib = (255.999 * b.clamp(0.0, 1.0)) as u8;

        (ir, ig, ib)
    }
}

impl Add for Color {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.r + rhs.r, self.g + rhs.g, self.b + rhs.b)
    }
}

impl AddAssign for Color {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.r += rhs.r;
        self.g += rhs.g;
        self.b += rhs.b;
    }
}

impl Mul<f64> for Color {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: f64) -> Self {
        Self::new(self.r * rhs, self.g * rhs, self.b * rhs)
    }
}

impl Mul<Color> for Color {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        Self::new(self.r * rhs.r, self.g * rhs.g, self.b * rhs.b)
    }
}
