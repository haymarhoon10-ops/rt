use crate::camera::Camera;
use crate::color::Color;
use crate::light::PointLight;
use crate::material::Material;
use crate::math::Vec3;
use crate::scene::Scene;
use crate::shapes::{Cube, Cylinder, Plane, Sphere};

/// Scene 1: A scene with a sphere on a flat ground with light and visible shadow.
pub fn build_scene1(aspect_ratio: f64) -> Scene {
    let camera = Camera::new(
        Vec3::new(0.0, 2.0, 5.0),
        Vec3::new(0.0, 0.8, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        50.0,
        aspect_ratio,
    );
    let mut scene = Scene::new(camera);
    scene.set_brightness(1.2);
    scene.set_ambient(0.12);

    // Ground plane
    scene.add_object(Box::new(Plane::new(
        Vec3::zero(),
        Vec3::new(0.0, 1.0, 0.0),
        Material::matte(Color::new(0.75, 0.75, 0.78)),
    )));

    // Sphere (center: (0, 1, 0), radius: 1.0)
    scene.add_object(Box::new(Sphere::new(
        Vec3::new(0.0, 1.0, 0.0),
        1.0,
        Material::glossy(Color::new(0.85, 0.2, 0.2)),
    )));

    // Key light positioned to cast a distinct shadow to the right-back
    scene.add_light(PointLight::white(Vec3::new(3.0, 6.0, 4.0), 1.2));
    // Soft fill light
    scene.add_light(PointLight::new(Vec3::new(-4.0, 3.0, 2.0), Color::new(0.6, 0.7, 0.9), 0.3));

    scene
}

/// Scene 2: A scene with a flat plane and a cube with lower brightness than in scene 1.
pub fn build_scene2(aspect_ratio: f64) -> Scene {
    let camera = Camera::new(
        Vec3::new(0.0, 2.5, 5.5),
        Vec3::new(0.0, 0.9, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        50.0,
        aspect_ratio,
    );
    let mut scene = Scene::new(camera);
    // Notice: significantly lower brightness than scene 1 (0.45 vs 1.2)
    scene.set_brightness(0.45);
    scene.set_ambient(0.08);

    // Ground plane
    scene.add_object(Box::new(Plane::new(
        Vec3::zero(),
        Vec3::new(0.0, 1.0, 0.0),
        Material::matte(Color::new(0.7, 0.7, 0.75)),
    )));

    // Cube (center: (0, 0.9, 0), size: (1.8, 1.8, 1.8))
    scene.add_object(Box::new(Cube::new(
        Vec3::new(0.0, 0.9, 0.0),
        Vec3::new(1.8, 1.8, 1.8),
        Material::glossy(Color::new(0.2, 0.5, 0.85)),
    )));

    // Key light with lower intensity to emphasize the dim lighting
    scene.add_light(PointLight::white(Vec3::new(3.5, 5.5, 3.0), 0.9));

    scene
}

/// Scene 3: A scene with one of each of all 4 objects (sphere, cube, cylinder, flat plane).
pub fn build_scene3(aspect_ratio: f64) -> Scene {
    let camera = Camera::new(
        Vec3::new(0.0, 3.5, 6.5),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        55.0,
        aspect_ratio,
    );
    let mut scene = Scene::new(camera);
    scene.set_brightness(1.0);
    scene.set_ambient(0.12);

    // 1. Flat plane (ground)
    scene.add_object(Box::new(Plane::new(
        Vec3::zero(),
        Vec3::new(0.0, 1.0, 0.0),
        Material::matte(Color::new(0.72, 0.72, 0.75)),
    )));

    // 2. Sphere (red glossy, placed on left)
    scene.add_object(Box::new(Sphere::new(
        Vec3::new(-2.2, 1.0, 0.2),
        1.0,
        Material::glossy(Color::new(0.85, 0.18, 0.18)),
    )));

    // 3. Cylinder (green diffuse, standing vertical in center-back)
    scene.add_object(Box::new(Cylinder::vertical(
        Vec3::new(0.0, 1.25, -0.8),
        0.75,
        2.5,
        Material::diffuse(Color::new(0.18, 0.75, 0.25)),
    )));

    // 4. Cube (blue metallic, placed on right)
    scene.add_object(Box::new(Cube::new(
        Vec3::new(2.1, 0.85, 0.2),
        Vec3::new(1.7, 1.7, 1.7),
        Material::metal(Color::new(0.2, 0.45, 0.9), 0.7, 48.0),
    )));

    // Main key light casting clear shadows
    scene.add_light(PointLight::white(Vec3::new(4.0, 8.0, 5.0), 1.3));
    // Soft fill light
    scene.add_light(PointLight::new(Vec3::new(-5.0, 4.0, 3.0), Color::new(0.6, 0.7, 0.9), 0.35));

    scene
}

/// Scene 4: Identical to Scene 3, but viewed from a different camera position and angle.
pub fn build_scene4(aspect_ratio: f64) -> Scene {
    let mut scene = build_scene3(aspect_ratio);
    // Move camera to a high right side-angle perspective looking down at all 4 objects
    scene.set_camera(Camera::new(
        Vec3::new(5.5, 4.5, 2.5),
        Vec3::new(0.0, 0.9, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        52.0,
        aspect_ratio,
    ));
    scene
}
