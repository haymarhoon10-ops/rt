use crate::camera::Camera;
use crate::color::Color;
use crate::light::PointLight;
use crate::math::{Ray, Vec3};
use crate::shapes::{HitRecord, Hittable};

/// Container holding all objects, lights, camera, and environment settings.
pub struct Scene {
    pub objects: Vec<Box<dyn Hittable>>,
    pub lights: Vec<PointLight>,
    pub camera: Camera,
    pub ambient_light: f64,
    pub background_color: Color,
    pub global_brightness: f64,
}

impl Scene {
    pub fn new(camera: Camera) -> Self {
        Self {
            objects: Vec::new(),
            lights: Vec::new(),
            camera,
            ambient_light: 0.2,
            background_color: Color::new(0.05, 0.05, 0.08),
            global_brightness: 1.0,
        }
    }

    pub fn add_object(&mut self, object: Box<dyn Hittable>) {
        self.objects.push(object);
    }

    pub fn add_light(&mut self, light: PointLight) {
        self.lights.push(light);
    }

    pub fn set_camera(&mut self, camera: Camera) {
        self.camera = camera;
    }

    pub fn set_camera_position(&mut self, look_from: Vec3) {
        self.camera.set_position(look_from);
    }

    pub fn set_camera_target(&mut self, look_at: Vec3) {
        self.camera.set_target(look_at);
    }

    pub fn set_brightness(&mut self, brightness: f64) {
        self.global_brightness = brightness.max(0.0);
    }

    pub fn set_ambient(&mut self, ambient: f64) {
        self.ambient_light = ambient.clamp(0.0, 1.0);
    }

    /// Casts a shadow ray from a surface point towards a light source to check if it is occluded.
    fn is_in_shadow(&self, point: Vec3, normal: Vec3, light: &PointLight) -> bool {
        let (light_dir, light_dist) = light.direction_from(&point);
        // Small bias to prevent self-shadowing acne
        let shadow_origin = point + normal * 1e-4;
        let shadow_ray = Ray::new(shadow_origin, light_dir);
        let max_dist = (light_dist - 1e-4).max(1e-4);

        for obj in &self.objects {
            if obj.hit(&shadow_ray, 1e-4, max_dist).is_some() {
                return true;
            }
        }
        false
    }

    /// Traces a ray into the scene, returning the resulting pixel color.
    pub fn trace_ray(&self, ray: &Ray) -> Color {
        let mut closest_hit: Option<HitRecord> = None;
        let mut closest_t = f64::INFINITY;

        // Find closest intersecting object
        for obj in &self.objects {
            if let Some(hit) = obj.hit(ray, 0.001, closest_t) {
                closest_t = hit.t;
                closest_hit = Some(hit);
            }
        }

        if let Some(hit) = closest_hit {
            let view_dir = -ray.direction;
            let mut final_color = Color::black();

            if self.lights.is_empty() {
                return hit.material.albedo
                    * (hit.material.ambient * self.ambient_light * self.global_brightness);
            }

            // Accumulate lighting from all point lights
            for light in &self.lights {
                let (light_dir, _) = light.direction_from(&hit.point);
                let in_shadow = self.is_in_shadow(hit.point, hit.normal, light);

                let light_contrib = hit.material.shade(
                    hit.normal,
                    view_dir,
                    light_dir,
                    light.color,
                    light.intensity * self.global_brightness,
                    in_shadow,
                    self.ambient_light * self.global_brightness,
                );

                final_color += light_contrib;
            }

            final_color.clamp(0.0, 1.0)
        } else {
            self.background_color
        }
    }
}
