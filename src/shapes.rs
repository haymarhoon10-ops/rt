use crate::material::Material;
use crate::math::{Ray, Vec3};

/// Stores information about a ray-surface intersection.
#[derive(Clone, Copy, Debug)]
pub struct HitRecord {
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Material,
    pub t: f64,
}

impl HitRecord {
    pub fn new(point: Vec3, outward_normal: Vec3, material: Material, t: f64, ray: &Ray) -> Self {
        // Ensure normal always points against the incoming ray direction
        let front_face = ray.direction.dot(&outward_normal) < 0.0;
        let normal = if front_face {
            outward_normal
        } else {
            -outward_normal
        };
        Self {
            point,
            normal,
            material,
            t,
        }
    }
}

/// Trait implemented by all renderable 3D objects.
pub trait Hittable: Send + Sync {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;
}

// -----------------------------------------------------------------------------
// 1. SPHERE
// -----------------------------------------------------------------------------

pub struct Sphere {
    pub center: Vec3,
    pub radius: f64,
    pub material: Material,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f64, material: Material) -> Self {
        Self {
            center,
            radius,
            material,
        }
    }

    /// Change the sphere's location in 3D space.
    pub fn set_center(&mut self, center: Vec3) {
        self.center = center;
    }
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let oc = ray.origin - self.center;
        let a = ray.direction.length_squared();
        let half_b = oc.dot(&ray.direction);
        let c = oc.length_squared() - self.radius * self.radius;

        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return None;
        }

        let sqrtd = discriminant.sqrt();
        let mut root = (-half_b - sqrtd) / a;
        if root < t_min || root > t_max {
            root = (-half_b + sqrtd) / a;
            if root < t_min || root > t_max {
                return None;
            }
        }

        let point = ray.at(root);
        let outward_normal = (point - self.center) / self.radius;

        Some(HitRecord::new(
            point,
            outward_normal,
            self.material,
            root,
            ray,
        ))
    }
}

// -----------------------------------------------------------------------------
// 2. FLAT PLANE
// -----------------------------------------------------------------------------

pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Material,
}

impl Plane {
    pub fn new(point: Vec3, normal: Vec3, material: Material) -> Self {
        Self {
            point,
            normal: normal.normalize(),
            material,
        }
    }

    /// Change the plane's position.
    pub fn set_point(&mut self, point: Vec3) {
        self.point = point;
    }
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let denom = self.normal.dot(&ray.direction);
        if denom.abs() < 1e-8 {
            return None;
        }

        let t = (self.point - ray.origin).dot(&self.normal) / denom;
        if t < t_min || t > t_max {
            return None;
        }

        let point = ray.at(t);
        Some(HitRecord::new(
            point,
            self.normal,
            self.material,
            t,
            ray,
        ))
    }
}

// -----------------------------------------------------------------------------
// 3. CUBE / BOX (Axis-Aligned Bounding Box)
// -----------------------------------------------------------------------------

pub struct Cube {
    pub center: Vec3,
    pub size: Vec3,
    pub material: Material,
    pub min: Vec3,
    pub max: Vec3,
}

impl Cube {
    pub fn new(center: Vec3, size: Vec3, material: Material) -> Self {
        let half = size * 0.5;
        Self {
            center,
            size,
            material,
            min: center - half,
            max: center + half,
        }
    }

    /// Change the cube's location.
    pub fn set_center(&mut self, center: Vec3) {
        self.center = center;
        let half = self.size * 0.5;
        self.min = center - half;
        self.max = center + half;
    }

    fn face_normal(&self, point: &Vec3) -> Vec3 {
        let local_p = *point - self.center;
        let half = self.size * 0.5;

        let nx = local_p.x / half.x;
        let ny = local_p.y / half.y;
        let nz = local_p.z / half.z;

        let abs_x = nx.abs();
        let abs_y = ny.abs();
        let abs_z = nz.abs();

        if abs_x >= abs_y && abs_x >= abs_z {
            Vec3::new(if nx > 0.0 { 1.0 } else { -1.0 }, 0.0, 0.0)
        } else if abs_y >= abs_x && abs_y >= abs_z {
            Vec3::new(0.0, if ny > 0.0 { 1.0 } else { -1.0 }, 0.0)
        } else {
            Vec3::new(0.0, 0.0, if nz > 0.0 { 1.0 } else { -1.0 })
        }
    }
}

impl Hittable for Cube {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut t_near = -f64::INFINITY;
        let mut t_far = f64::INFINITY;

        // Check slabs for X, Y, and Z
        for i in 0..3 {
            let (origin_i, dir_i, min_i, max_i) = match i {
                0 => (ray.origin.x, ray.direction.x, self.min.x, self.max.x),
                1 => (ray.origin.y, ray.direction.y, self.min.y, self.max.y),
                _ => (ray.origin.z, ray.direction.z, self.min.z, self.max.z),
            };

            if dir_i.abs() < 1e-9 {
                if origin_i < min_i || origin_i > max_i {
                    return None;
                }
            } else {
                let inv_d = 1.0 / dir_i;
                let mut t0 = (min_i - origin_i) * inv_d;
                let mut t1 = (max_i - origin_i) * inv_d;
                if t0 > t1 {
                    std::mem::swap(&mut t0, &mut t1);
                }
                t_near = t_near.max(t0);
                t_far = t_far.min(t1);

                if t_near > t_far {
                    return None;
                }
            }
        }

        let hit_t = if t_near >= t_min {
            t_near
        } else if t_far >= t_min {
            t_far
        } else {
            return None;
        };

        if hit_t > t_max {
            return None;
        }

        let point = ray.at(hit_t);
        let outward_normal = self.face_normal(&point);

        Some(HitRecord::new(
            point,
            outward_normal,
            self.material,
            hit_t,
            ray,
        ))
    }
}

// -----------------------------------------------------------------------------
// 4. CYLINDER (With curved body and circular end caps)
// -----------------------------------------------------------------------------

pub struct Cylinder {
    pub center: Vec3,
    pub axis: Vec3,
    pub radius: f64,
    pub height: f64,
    pub material: Material,
}

impl Cylinder {
    pub fn new(center: Vec3, axis: Vec3, radius: f64, height: f64, material: Material) -> Self {
        Self {
            center,
            axis: axis.normalize(),
            radius,
            height,
            material,
        }
    }

    /// Convenient constructor for an upright vertical cylinder.
    pub fn vertical(center: Vec3, radius: f64, height: f64, material: Material) -> Self {
        Self::new(center, Vec3::new(0.0, 1.0, 0.0), radius, height, material)
    }

    /// Change the cylinder's location.
    pub fn set_center(&mut self, center: Vec3) {
        self.center = center;
    }
}

impl Hittable for Cylinder {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let half_h = self.height * 0.5;
        let mut best_t = t_max;
        let mut best_hit: Option<(f64, Vec3)> = None;

        // 1. Curved body intersection
        let dp = ray.origin - self.center;
        let v_proj = self.axis * ray.direction.dot(&self.axis);
        let v_perp = ray.direction - v_proj;

        let dp_proj = self.axis * dp.dot(&self.axis);
        let dp_perp = dp - dp_proj;

        let a = v_perp.length_squared();
        if a > 1e-9 {
            let half_b = dp_perp.dot(&v_perp);
            let c = dp_perp.length_squared() - self.radius * self.radius;
            let disc = half_b * half_b - a * c;

            if disc >= 0.0 {
                let sqrtd = disc.sqrt();
                for &root in &[(-half_b - sqrtd) / a, (-half_b + sqrtd) / a] {
                    if root >= t_min && root < best_t {
                        let pt = ray.at(root);
                        let y = (pt - self.center).dot(&self.axis);
                        if y >= -half_h && y <= half_h {
                            best_t = root;
                            let normal = ((pt - self.center) - self.axis * y) / self.radius;
                            best_hit = Some((root, normal));
                            break;
                        }
                    }
                }
            }
        }

        // 2. Top and bottom circular end caps
        for sign in &[1.0, -1.0] {
            let cap_normal = self.axis * *sign;
            let cap_center = self.center + cap_normal * half_h;
            let denom = ray.direction.dot(&cap_normal);

            if denom.abs() > 1e-8 {
                let t = (cap_center - ray.origin).dot(&cap_normal) / denom;
                if t >= t_min && t < best_t {
                    let pt = ray.at(t);
                    let diff = pt - cap_center;
                    if diff.length_squared() <= self.radius * self.radius {
                        best_t = t;
                        best_hit = Some((t, cap_normal));
                    }
                }
            }
        }

        if let Some((t, outward_normal)) = best_hit {
            let point = ray.at(t);
            Some(HitRecord::new(
                point,
                outward_normal,
                self.material,
                t,
                ray,
            ))
        } else {
            None
        }
    }
}
