# Ray Tracer (`rt`)

# Scene 1 — Sphere + plane
cargo run -- -s 1 -w 800 -h 600 -o scene1.ppm

# Scene 2 — Cube + plane, lower brightness
cargo run -- -s 2 -w 800 -h 600 -o scene2.ppm

# Scene 3 — All 4 objects
cargo run -- -s 3 -w 800 -h 600 -o scene3.ppm

# Scene 4 — Same objects as Scene 3, different camera
cargo run -- -s 4 -w 800 -h 600 -o scene4.ppm

# Quick low-resolution test
cargo run -- -s 3 -w 400 -h 300 -o preview.ppm

# Change brightness
cargo run -- -s 3 -w 400 -h 300 --brightness 0.5 -o dark.ppm

# Change camera position
cargo run -- -s 3 -w 400 -h 300 --cam-pos 5,4,5 -o moved_camera.ppm

# Change where camera is looking
cargo run -- -s 3 -w 400 -h 300 --cam-target 0,1,0 -o target_test.ppm

# Change both camera position and target
cargo run -- -s 3 -w 400 -h 300 --cam-pos 5,4,5 --cam-target 0,1,0 -o camera_test.ppm

# Change field of view
cargo run -- -s 3 -w 400 -h 300 --fov 70 -o fov_test.ppm

# Change number of rendering threads
cargo run -- -s 3 -w 400 -h 300 --threads 8 -o threaded.ppm

# Disable gamma correction
cargo run -- -s 3 -w 400 -h 300 --no-gamma -o no_gamma.ppm

# Generate all required audit images
cargo run -- --generate-all

---

## Table of Contents

- [Overview](#overview)
- [Features](#features)
- [The 4 Mandatory Audit Images](#the-4-mandatory-audit-images)
- [How to Build and Run](#how-to-build-and-run)
- [CLI Reference](#cli-reference)
- [Code Examples & Documentation](#code-examples--documentation)
  - [1. Creating Geometric Primitives](#1-creating-geometric-primitives)
    - [Sphere](#sphere)
    - [Cube](#cube)
    - [Flat Plane](#flat-plane)
    - [Cylinder](#cylinder)
  - [2. Changing Object Locations](#2-changing-object-locations)
  - [3. Changing Scene Brightness](#3-changing-scene-brightness)
  - [4. Moving Camera Position and Angle](#4-moving-camera-position-and-angle)
  - [5. Changing Image Resolution](#5-changing-image-resolution)
- [Step-by-Step Audit Guide](#step-by-step-audit-guide)
- [Mathematical & Geometric Principles](#mathematical--geometric-principles)

---

## Overview

Ray tracing is a technique for generating computer images by tracing the path of light through pixels in an image plane and simulating the effects of its encounters with virtual objects. This engine calculates intersections, surface normals, lighting (ambient, diffuse, specular), and occlusion-based hard shadows for multiple primitive shapes.

Images are output in ASCII **PPM (P3)** format, adhering strictly to the specification:
```text
P3
<width> <height>
255
<r> <g> <b>
...
```

---

## Features

- **4 Geometric Primitives**:
  - **Sphere**: Analytical ray-sphere quadratic intersection with exact surface normals.
  - **Cube / Box**: Kay-Kajiya / Smits slab method for axis-aligned bounding boxes with face normal calculation.
  - **Flat Plane**: Infinite plane intersection with bidirectional normal support.
  - **Cylinder**: Finite cylinder intersection covering both the curved body and planar circular end-caps.
- **Lighting & Shadows**:
  - Point light sources with configurable 3D position, color, and intensity.
  - Ambient lighting and global brightness controls.
  - Ray-cast shadow occlusion testing (`is_occluded`) producing crisp, realistic shadows.
- **Flexible Camera**:
  - Configurable eye position (`look_from`), target (`look_at`), up-vector, and vertical FOV.
  - Perspective projection with aspect ratio preservation.
- **Performance**:
  - Multi-threaded scanline rendering utilizing `std::thread::scope`.
  - Zero external crate dependencies (uses only Rust standard library `std`).
  - Capable of rendering 800x600 images in under a second in release mode.
- **PPM Exporter**:
  - Streaming, buffered P3 writer with optional gamma 2.2 correction (`sqrt`).

---

## The 4 Mandatory Audit Images

All 4 required images are rendered at **800x600** resolution and committed under the `scenes/` directory:

| Image File | Description | Key Elements |
|---|---|---|
| `scenes/scene1_sphere.ppm` | **Scene 1: Sphere** | Glossy red sphere sitting on a neutral ground plane with a bright point light casting a sharp shadow. |
| `scenes/scene2_cube_plane.ppm` | **Scene 2: Cube & Plane (Dimmer)** | Blue cube on a ground plane with significantly lower brightness (`0.45` vs `1.2`), casting a distinct shadow. |
| `scenes/scene3_all_objects.ppm` | **Scene 3: All 4 Objects** | Contains one of each object: sphere, cube, cylinder, and flat plane with clear shadows. |
| `scenes/scene4_perspective.ppm` | **Scene 4: Alternate Angle** | Same objects and lighting as Scene 3, rendered from a different camera position and angle. |

You can re-render all 4 images anytime by running:
```bash
cargo run --release -- --generate-all
```

---

## How to Build and Run

### Default Rendering to Stdout (PPM output)
As requested by the subject:
```bash
cargo run > output.ppm
```

### Save Directly to a File
```bash
cargo run -- -s 1 -o scene1.ppm
```

### Reduce Resolution for Fast Testing
Reduce resolution to 200x150 or 400x300 for instantaneous rendering:
```bash
cargo run -- -s 3 -w 400 -h 300 -o preview.ppm
```

### Render with Custom Camera and Brightness
```bash
cargo run -- -s 3 --cam-pos 4,4,4 --cam-target 0,1,0 --brightness 1.5 -o custom.ppm
```

---

## CLI Reference

```text
USAGE:
    rt [OPTIONS]
    cargo run -- [OPTIONS] > output.ppm

OPTIONS:
    -s, --scene <1|2|3|4>      Preset scene to render (default: 1)
                               1: Sphere with shadows
                               2: Plane and cube with lower brightness
                               3: All 4 objects (sphere, cube, cylinder, plane)
                               4: All 4 objects from different camera angle
    -w, --width <INT>          Image width in pixels (default: 800)
    -h, --height <INT>         Image height in pixels (default: 600)
    -o, --output <PATH>        Output PPM file path (default: stdout)
    -b, --brightness <FLOAT>   Global brightness multiplier (overrides scene default)
        --cam-pos <X,Y,Z>      Camera eye position (e.g. 0,2,5)
        --cam-target <X,Y,Z>   Camera look-at target (e.g. 0,1,0)
        --fov <FLOAT>          Camera vertical field of view in degrees
    -t, --threads <INT>        Number of rendering threads (default: 4)
        --no-gamma             Disable gamma correction (default: enabled)
        --generate-all         Generate and save all 4 required audit scenes (800x600)
        --help                 Print this help information
```

---

## Code Examples & Documentation

### 1. Creating Geometric Primitives

#### Sphere
A sphere is defined by its center point `Vec3`, a radius `f64`, and a `Material`:
```rust
use rt::math::Vec3;
use rt::color::Color;
use rt::material::Material;
use rt::shapes::Sphere;

// Create a red glossy sphere of radius 1.0 centered at (0, 1, 0)
let sphere = Sphere::new(
    Vec3::new(0.0, 1.0, 0.0),
    1.0,
    Material::glossy(Color::new(0.85, 0.2, 0.2)),
);
```

#### Cube
A cube (axis-aligned bounding box) is defined by its center point `Vec3`, size dimensions `Vec3(width, height, depth)`, and a `Material`:
```rust
use rt::math::Vec3;
use rt::color::Color;
use rt::material::Material;
use rt::shapes::Cube;

// Create a blue metallic cube with dimensions 1.8 x 1.8 x 1.8 centered at (2.0, 0.9, 0.0)
let cube = Cube::new(
    Vec3::new(2.0, 0.9, 0.0),
    Vec3::new(1.8, 1.8, 1.8),
    Material::metal(Color::new(0.2, 0.5, 0.9), 0.7, 48.0),
);
```

#### Flat Plane
A flat plane is defined by a point on the plane `Vec3`, a surface normal `Vec3`, and a `Material`:
```rust
use rt::math::Vec3;
use rt::color::Color;
use rt::material::Material;
use rt::shapes::Plane;

// Create a horizontal ground plane at y = 0 with normal pointing upwards (0, 1, 0)
let plane = Plane::new(
    Vec3::new(0.0, 0.0, 0.0),
    Vec3::new(0.0, 1.0, 0.0),
    Material::matte(Color::new(0.75, 0.75, 0.78)),
);
```

#### Cylinder
A cylinder is defined by its center `Vec3`, orientation axis `Vec3`, radius `f64`, height `f64`, and `Material`. It includes both the curved cylindrical body and circular end caps:
```rust
use rt::math::Vec3;
use rt::color::Color;
use rt::material::Material;
use rt::shapes::Cylinder;

// Create a vertical green cylinder of radius 0.75 and height 2.5 centered at (0.0, 1.25, -1.0)
let cylinder = Cylinder::vertical(
    Vec3::new(0.0, 1.25, -1.0),
    0.75,
    2.5,
    Material::diffuse(Color::new(0.2, 0.8, 0.25)),
);
```

---

### 2. Changing Object Locations

Every object provides convenient methods to relocate it before rendering:

```rust
// Relocate sphere center to (1, 1, 1) as mentioned in the project subject
let mut sphere = Sphere::new(Vec3::zero(), 1.0, Material::default());
sphere.set_center(Vec3::new(1.0, 1.0, 1.0));

// Relocate cube center to (3, 2, 1)
let mut cube = Cube::new(Vec3::zero(), Vec3::new(2.0, 2.0, 2.0), Material::default());
cube.set_center(Vec3::new(3.0, 2.0, 1.0));

// Move plane position
let mut plane = Plane::new(Vec3::zero(), Vec3::new(0.0, 1.0, 0.0), Material::default());
plane.set_point(Vec3::new(0.0, -2.0, 0.0));

// Relocate cylinder center
let mut cylinder = Cylinder::vertical(Vec3::zero(), 1.0, 2.0, Material::default());
cylinder.set_center(Vec3::new(-1.0, 1.5, 2.0));
```

---

### 3. Changing Scene Brightness

Brightness can be modified both via the programmatic API and via the CLI.

#### Via Code:
```rust
// Set global scene brightness multiplier (e.g. 1.5 for bright, 0.45 for dim)
scene.set_brightness(0.5);

// Set ambient light factor
scene.set_ambient(0.1);

// Configure point light intensity
let mut light = PointLight::white(Vec3::new(3.0, 6.0, 4.0), 1.2);
light.set_intensity(0.6); // reduce intensity
scene.add_light(light);
```

#### Via CLI:
```bash
# Render scene 1 with reduced brightness (0.5)
cargo run -- -s 1 --brightness 0.5 -o dim_scene1.ppm

# Render scene 2 with increased brightness (1.5)
cargo run -- -s 2 --brightness 1.5 -o bright_scene2.ppm
```

---

### 4. Moving Camera Position and Angle

Camera position, look-at target, and FOV can be modified both programmatically and via CLI.

#### Via Code:
```rust
use rt::camera::Camera;
use rt::math::Vec3;

// 1. Move camera position directly
scene.set_camera_position(Vec3::new(5.0, 3.0, 4.0));

// 2. Change target point (look-at angle)
scene.set_camera_target(Vec3::new(0.0, 0.5, 0.0));

// 3. Or instantiate a completely new camera
let aspect_ratio = 800.0 / 600.0;
let new_camera = Camera::new(
    Vec3::new(6.0, 4.5, 2.5),  // look_from (eye position)
    Vec3::new(0.0, 0.9, 0.0),  // look_at (target)
    Vec3::new(0.0, 1.0, 0.0),  // up vector
    52.0,                     // vertical FOV in degrees
    aspect_ratio,             // aspect ratio
);
scene.set_camera(new_camera);
```

#### Via CLI:
```bash
# Move camera to (5, 4, 3) looking at (0, 1, 0)
cargo run -- -s 3 --cam-pos 5,4,3 --cam-target 0,1,0 -o moved_camera.ppm

# Change FOV to wide angle (75 degrees)
cargo run -- -s 3 --fov 75 -o wide_angle.ppm
```

---

### 5. Changing Image Resolution

Image resolution can be adjusted at runtime to balance render speed and visual quality.

#### Via Code:
```rust
use rt::renderer::render;

// Render scene at 400x300 preview using 4 threads
let preview_image = render(&scene, 400, 300, 4);
```

#### Via CLI:
```bash
# Low resolution (fast preview: ~0.05 seconds):
cargo run -- -s 3 -w 200 -h 150 -o test_low.ppm

# Standard resolution (800x600):
cargo run -- -s 3 -w 800 -h 600 -o scene3.ppm

# High resolution (1600x1200):
cargo run -- -s 3 -w 1600 -h 1200 -o high_res.ppm
```

---

## Step-by-Step Audit Guide

Follow these steps to answer every question in the audit evaluation:

### Question 1 & 2: Construct any scene and verify image correspondence
Run Scene 3 (which includes at least one of all 4 objects: sphere, cube, cylinder, flat plane):
```bash
cargo run -- -s 3 -o audit_scene.ppm
```
Verify the output contains a red sphere, a blue cube, a green cylinder, and a ground plane, each casting clear shadows.

### Question 3: Is it possible to reduce the resolution of the output image?
Yes! Simply pass `-w` and `-h`:
```bash
cargo run -- -s 3 -w 200 -h 150 -o reduced.ppm
```
Check header of `reduced.ppm`:
```bash
head -n 3 reduced.ppm
# Prints:
# P3
# 200 150
# 255
```

### Question 4: Move the camera and render the same scene from a different perspective
Render Scene 3 from two different perspectives:
```bash
# Perspective A: Front view
cargo run -- -s 3 -o angle_front.ppm

# Perspective B: Side view
cargo run -- -s 4 -o angle_side.ppm
```
Or use `--cam-pos`:
```bash
cargo run -- -s 3 --cam-pos 5,4,2 -o angle_custom.ppm
```
Observe that the 4 objects remain identical, but are viewed from a completely different angle.

### Question 5: Did the student provide 4 .ppm pictures?
Yes, all 4 are located in the `scenes/` directory:
- `scenes/scene1_sphere.ppm`
- `scenes/scene2_cube_plane.ppm`
- `scenes/scene3_all_objects.ppm`
- `scenes/scene4_perspective.ppm`

### Question 6: Does one image consist of a scene with a sphere?
Yes: `scenes/scene1_sphere.ppm`.

### Question 7: Does one image consist of a scene with a plane and a cube with lower brightness?
Yes: `scenes/scene2_cube_plane.ppm` has lower brightness (`0.45`) compared to Scene 1 (`1.2`).

### Question 8: Does one image consist of one of each of all objects?
Yes: `scenes/scene3_all_objects.ppm` contains 1 sphere, 1 cube, 1 cylinder, and 1 flat plane.

### Question 9: Does one image show the same scene from a different perspective?
Yes: `scenes/scene4_perspective.ppm` renders the exact same scene from a distinct camera angle.

### Question 10: Are shadows visible across the images?
Yes! Every scene features point lights and occlusion-based shadow casting. The shadow cast by each object onto the ground and adjacent objects is prominently visible.

### Question 11: Is clear documentation provided?
Yes, this document provides complete instructions, API code examples, and CLI parameter breakdowns.

---

## Mathematical & Geometric Principles

### Ray Definition
A ray is parameterized as:
$$\mathbf{P}(t) = \mathbf{O} + t \mathbf{D}, \quad t \ge 0$$
where $\mathbf{O}$ is the ray origin, $\mathbf{D}$ is the normalized direction vector, and $t$ represents distance along the ray.

### Sphere Intersection
A sphere with center $\mathbf{C}$ and radius $r$ satisfies:
$$\|\mathbf{P} - \mathbf{C}\|^2 = r^2$$
Substituting the ray equation yields the quadratic equation:
$$a t^2 + 2 b t + c = 0$$
where $a = \|\mathbf{D}\|^2 = 1$, $b = (\mathbf{O} - \mathbf{C}) \cdot \mathbf{D}$, and $c = \|\mathbf{O} - \mathbf{C}\|^2 - r^2$.
Surface normal at hit point $\mathbf{P}$ is $\mathbf{N} = \frac{\mathbf{P} - \mathbf{C}}{r}$.

### Plane Intersection
An infinite plane defined by point $\mathbf{P}_0$ and normal $\mathbf{N}$ satisfies:
$$(\mathbf{P} - \mathbf{P}_0) \cdot \mathbf{N} = 0$$
Substituting $\mathbf{P}(t)$ gives:
$$t = \frac{(\mathbf{P}_0 - \mathbf{O}) \cdot \mathbf{N}}{\mathbf{D} \cdot \mathbf{N}}$$

### Cube (AABB) Slab Intersection
For each axis $i \in \{x, y, z\}$:
$$t_{0, i} = \frac{\text{min}_i - O_i}{D_i}, \quad t_{1, i} = \frac{\text{max}_i - O_i}{D_i}$$
The ray intersects the box if $\max(t_{\text{near}}) \le \min(t_{\text{far}})$.

### Cylinder Intersection
A finite cylinder with center $\mathbf{C}$, height $h$, radius $r$, and unit axis $\mathbf{A}$ projects the ray onto the plane perpendicular to $\mathbf{A}$. The curved surface equation is solved as a 2D circle quadratic, and valid roots are bounded by $|(\mathbf{P}(t) - \mathbf{C}) \cdot \mathbf{A}| \le \frac{h}{2}$. Planar cap disks at $\mathbf{C} \pm \frac{h}{2} \mathbf{A}$ are tested for ray-plane intersection within radius $r$.

### Shadow Occlusion
For a hit point $\mathbf{P}$ with normal $\mathbf{N}$ and light at $\mathbf{L}$:
$$\mathbf{L}_{\text{dir}} = \frac{\mathbf{L} - \mathbf{P}}{\|\mathbf{L} - \mathbf{P}\|}, \quad d_{\text{light}} = \|\mathbf{L} - \mathbf{P}\|$$
A shadow ray is cast from $\mathbf{P} + \epsilon \mathbf{N}$ toward $\mathbf{L}$. If any object intersects this ray for $t \in [\epsilon, d_{\text{light}} - \epsilon]$, the surface point is marked in shadow and illuminated solely by ambient light.
