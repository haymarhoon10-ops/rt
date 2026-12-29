use std::env;
use std::fs;
use std::io;
use std::process;

use rt::camera::Camera;
use rt::math::Vec3;
use rt::renderer::render;
use rt::scenes::{build_scene1, build_scene2, build_scene3, build_scene4};

struct CliConfig {
    scene_id: u32,
    width: usize,
    height: usize,
    output_path: Option<String>,
    brightness: Option<f64>,
    cam_pos: Option<Vec3>,
    cam_target: Option<Vec3>,
    fov: Option<f64>,
    threads: usize,
    gamma: bool,
    generate_all: bool,
}

fn parse_vec3(s: &str) -> Option<Vec3> {
    let parts: Vec<&str> = s.split(',').collect();
    if parts.len() == 3 {
        let x = parts[0].trim().parse::<f64>().ok()?;
        let y = parts[1].trim().parse::<f64>().ok()?;
        let z = parts[2].trim().parse::<f64>().ok()?;
        Some(Vec3::new(x, y, z))
    } else {
        None
    }
}

fn print_help() {
    eprintln!(
        r#"Ray Tracer (rt) - Reboot01 Raytracer

USAGE:
    rt [OPTIONS]
    cargo run -- [OPTIONS] > output.ppm

OPTIONS:
    -s, --scene <1|2|3|4>      Scene preset to render (default: 1)
                               1: Sphere with shadows
                               2: Plane and cube with lower brightness
                               3: All 4 objects (sphere, cube, cylinder, plane)
                               4: All 4 objects from different camera angle
    -w, --width <INT>          Image width in pixels (default: 800)
    -h, --height <INT>         Image height in pixels (default: 600)
    -o, --output <PATH>        Output PPM file path (default: stdout)
    -b, --brightness <FLOAT>   Global brightness multiplier (overrides scene default)
        --cam-pos <X,Y,Z>      Camera position (e.g. 0,2,5)
        --cam-target <X,Y,Z>   Camera look-at target (e.g. 0,1,0)
        --fov <FLOAT>          Camera vertical field of view in degrees
    -t, --threads <INT>        Number of rendering threads (default: 4)
        --no-gamma             Disable gamma correction (default: enabled)
        --generate-all         Generate and save all 4 required audit scenes (800x600)
        --help                 Print help information

EXAMPLES:
    # Render default scene (800x600) to output.ppm via stdout:
    cargo run > output.ppm

    # Render scene 3 at reduced resolution (400x300) for fast preview:
    cargo run -- -s 3 -w 400 -h 300 -o preview.ppm

    # Move camera position and change brightness:
    cargo run -- -s 3 --cam-pos 4,4,4 --brightness 1.5 -o custom.ppm

    # Generate all 4 required audit images at 800x600:
    cargo run -- --generate-all
"#
    );
}

fn parse_args() -> CliConfig {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut config = CliConfig {
        scene_id: 1,
        width: 800,
        height: 600,
        output_path: None,
        brightness: None,
        cam_pos: None,
        cam_target: None,
        fov: None,
        threads: 4,
        gamma: true,
        generate_all: false,
    };

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-help" => {
                print_help();
                process::exit(0);
            }
            "-s" | "--scene" => {
                if i + 1 < args.len() {
                    config.scene_id = args[i + 1].parse().unwrap_or(1);
                    i += 1;
                }
            }
            "1" | "2" | "3" | "4" => {
                config.scene_id = args[i].parse().unwrap_or(1);
            }
            "scene1" => config.scene_id = 1,
            "scene2" => config.scene_id = 2,
            "scene3" => config.scene_id = 3,
            "scene4" => config.scene_id = 4,
            "-w" | "--width" => {
                if i + 1 < args.len() {
                    config.width = args[i + 1].parse().unwrap_or(800);
                    i += 1;
                }
            }
            "-h" | "--height" => {
                if i + 1 < args.len() {
                    config.height = args[i + 1].parse().unwrap_or(600);
                    i += 1;
                }
            }
            "-o" | "--output" => {
                if i + 1 < args.len() {
                    config.output_path = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "-b" | "--brightness" => {
                if i + 1 < args.len() {
                    config.brightness = args[i + 1].parse().ok();
                    i += 1;
                }
            }
            "--cam-pos" => {
                if i + 1 < args.len() {
                    config.cam_pos = parse_vec3(&args[i + 1]);
                    i += 1;
                }
            }
            "--cam-target" => {
                if i + 1 < args.len() {
                    config.cam_target = parse_vec3(&args[i + 1]);
                    i += 1;
                }
            }
            "--fov" => {
                if i + 1 < args.len() {
                    config.fov = args[i + 1].parse().ok();
                    i += 1;
                }
            }
            "-t" | "--threads" => {
                if i + 1 < args.len() {
                    config.threads = args[i + 1].parse().unwrap_or(4);
                    i += 1;
                }
            }
            "--no-gamma" => {
                config.gamma = false;
            }
            "--generate-all" => {
                config.generate_all = true;
            }
            unknown => {
                eprintln!("Warning: unrecognized argument '{}'", unknown);
            }
        }
        i += 1;
    }

    config
}

fn render_single_scene(
    scene_id: u32,
    width: usize,
    height: usize,
    threads: usize,
    brightness: Option<f64>,
    cam_pos: Option<Vec3>,
    cam_target: Option<Vec3>,
    fov: Option<f64>,
) -> rt::ppm::ImageBuffer {
    let aspect_ratio = width as f64 / height as f64;
    let mut scene = match scene_id {
        1 => build_scene1(aspect_ratio),
        2 => build_scene2(aspect_ratio),
        3 => build_scene3(aspect_ratio),
        4 => build_scene4(aspect_ratio),
        _ => {
            eprintln!("Unknown scene id {}, defaulting to Scene 1", scene_id);
            build_scene1(aspect_ratio)
        }
    };

    if let Some(b) = brightness {
        scene.set_brightness(b);
    }

    if let Some(pos) = cam_pos {
        scene.set_camera_position(pos);
    }

    if let Some(tgt) = cam_target {
        scene.set_camera_target(tgt);
    }

    if let Some(f) = fov {
        scene.set_camera(Camera::new(
            scene.camera.origin,
            scene.camera.target,
            scene.camera.vup,
            f,
            aspect_ratio,
        ));
    }

    render(&scene, width, height, threads)
}

fn main() {
    let config = parse_args();

    if config.generate_all {
        let scenes_dir = "scenes";
        fs::create_dir_all(scenes_dir).unwrap_or_default();

        let tasks = [
            (1, "scenes/scene1_sphere.ppm", "Scene 1: Sphere with shadows"),
            (2, "scenes/scene2_cube_plane.ppm", "Scene 2: Plane and cube (dimmer)"),
            (3, "scenes/scene3_all_objects.ppm", "Scene 3: All 4 objects"),
            (4, "scenes/scene4_perspective.ppm", "Scene 4: All 4 objects (alternate camera)"),
        ];

        for (id, path, desc) in tasks {
            eprintln!("Rendering {} (800x600) -> {}...", desc, path);
            let img = render_single_scene(id, 800, 600, config.threads, None, None, None, None);
            img.save_to_file(path, config.gamma)
                .unwrap_or_else(|e| eprintln!("Error saving {}: {}", path, e));
            eprintln!("Saved {}", path);
        }
        eprintln!("All 4 audit scenes rendered successfully!");
        return;
    }

    let image = render_single_scene(
        config.scene_id,
        config.width,
        config.height,
        config.threads,
        config.brightness,
        config.cam_pos,
        config.cam_target,
        config.fov,
    );

    if let Some(path) = &config.output_path {
        image
            .save_to_file(path, config.gamma)
            .unwrap_or_else(|e| eprintln!("Failed to write to file '{}': {}", path, e));
        eprintln!("Rendered {}x{} scene {} to {}", config.width, config.height, config.scene_id, path);
    } else {
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        image
            .write_ppm(&mut handle, config.gamma)
            .unwrap_or_else(|e| eprintln!("Failed to write PPM to stdout: {}", e));
    }
}
