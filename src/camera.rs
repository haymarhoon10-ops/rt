use crate::math::{Ray, Vec3};

/// A perspective camera that generates rays through a 2D image plane.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub origin: Vec3,
    pub target: Vec3,
    pub vup: Vec3,
    pub vfov: f64,
    pub aspect_ratio: f64,
    pub lower_left_corner: Vec3,
    pub horizontal: Vec3,
    pub vertical: Vec3,
}

impl Camera {
    pub fn new(
        look_from: Vec3,
        look_at: Vec3,
        vup: Vec3,
        vfov_degrees: f64,
        aspect_ratio: f64,
    ) -> Self {
        let theta = vfov_degrees.to_radians();
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h;
        let viewport_width = aspect_ratio * viewport_height;

        let w = (look_from - look_at).normalize();
        let u = vup.cross(&w).normalize();
        let v = w.cross(&u);

        let origin = look_from;
        let horizontal = u * viewport_width;
        let vertical = v * viewport_height;
        let lower_left_corner = origin - horizontal / 2.0 - vertical / 2.0 - w;

        Self {
            origin,
            target: look_at,
            vup,
            vfov: vfov_degrees,
            aspect_ratio,
            lower_left_corner,
            horizontal,
            vertical,
        }
    }

    /// Generates a ray for pixel coordinate (x, y) given the image width and height.
    #[inline]
    pub fn ray_for_pixel(&self, x: f64, y: f64, width: f64, height: f64) -> Ray {
        let s = (x + 0.5) / width;
        let t = (height - 1.0 - y + 0.5) / height;
        let target = self.lower_left_corner + self.horizontal * s + self.vertical * t;
        Ray::new(self.origin, target - self.origin)
    }

    /// Moves the camera eye position to a new location.
    pub fn set_position(&mut self, look_from: Vec3) {
        *self = Self::new(look_from, self.target, self.vup, self.vfov, self.aspect_ratio);
    }

    /// Moves the camera look-at target.
    pub fn set_target(&mut self, look_at: Vec3) {
        *self = Self::new(self.origin, look_at, self.vup, self.vfov, self.aspect_ratio);
    }
}
