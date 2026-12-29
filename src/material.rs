use crate::color::Color;
use crate::math::Vec3;

/// Material surface properties for Blinn-Phong lighting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub albedo: Color,
    pub ambient: f64,
    pub diffuse: f64,
    pub specular: f64,
    pub shininess: f64,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            albedo: Color::new(0.8, 0.8, 0.8),
            ambient: 0.15,
            diffuse: 0.8,
            specular: 0.2,
            shininess: 32.0,
        }
    }
}

impl Material {
    /// Non-shiny, flat matte surface.
    pub fn matte(albedo: Color) -> Self {
        Self {
            albedo,
            ambient: 0.15,
            diffuse: 0.85,
            specular: 0.0,
            shininess: 1.0,
        }
    }

    /// Standard diffuse surface with a slight highlight.
    pub fn diffuse(albedo: Color) -> Self {
        Self {
            albedo,
            ambient: 0.15,
            diffuse: 0.8,
            specular: 0.2,
            shininess: 16.0,
        }
    }

    /// Glossy surface with a sharp specular highlight.
    pub fn glossy(albedo: Color) -> Self {
        Self {
            albedo,
            ambient: 0.1,
            diffuse: 0.6,
            specular: 0.6,
            shininess: 64.0,
        }
    }

    /// Metallic surface with strong specular reflection.
    pub fn metal(albedo: Color, specular: f64, shininess: f64) -> Self {
        Self {
            albedo,
            ambient: 0.05,
            diffuse: 0.4,
            specular,
            shininess,
        }
    }

    /// Computes the reflected color using ambient + diffuse + specular (Blinn-Phong) model.
    #[inline]
    pub fn shade(
        &self,
        normal: Vec3,
        view_dir: Vec3,
        light_dir: Vec3,
        light_color: Color,
        light_intensity: f64,
        in_shadow: bool,
        ambient_intensity: f64,
    ) -> Color {
        // 1. Ambient lighting (always present)
        let ambient_contrib = self.albedo * (self.ambient * ambient_intensity);

        // If the surface is blocked from light, only ambient light is visible
        if in_shadow {
            return ambient_contrib;
        }

        // Check if light is behind the surface
        let n_dot_l = normal.dot(&light_dir).max(0.0);
        if n_dot_l <= 0.0 {
            return ambient_contrib;
        }

        // 2. Diffuse reflection (Lambertian)
        let diffuse_contrib = self.albedo * light_color * (self.diffuse * n_dot_l * light_intensity);

        // 3. Specular highlight (Blinn-Phong)
        let mut specular_contrib = Color::black();
        if self.specular > 0.0 {
            let half_vec = (light_dir + view_dir).normalize();
            let n_dot_h = normal.dot(&half_vec).max(0.0);
            let spec_factor = n_dot_h.powf(self.shininess);
            specular_contrib = light_color * (self.specular * spec_factor * light_intensity);
        }

        ambient_contrib + diffuse_contrib + specular_contrib
    }
}
