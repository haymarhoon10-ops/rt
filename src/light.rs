use crate::color::Color;
use crate::math::Vec3;

/// A point light source radiating light equally in all directions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointLight {
    pub position: Vec3,
    pub color: Color,
    pub intensity: f64,
}

impl PointLight {
    pub fn new(position: Vec3, color: Color, intensity: f64) -> Self {
        Self {
            position,
            color,
            intensity,
        }
    }

    pub fn white(position: Vec3, intensity: f64) -> Self {
        Self::new(position, Color::white(), intensity)
    }

    /// Computes the normalized direction and distance from a surface point to the light.
    #[inline]
    pub fn direction_from(&self, point: &Vec3) -> (Vec3, f64) {
        let to_light = self.position - *point;
        let distance = to_light.length();
        let direction = if distance > 1e-12 {
            to_light / distance
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        (direction, distance)
    }
}
