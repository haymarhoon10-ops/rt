use crate::ppm::ImageBuffer;
use crate::scene::Scene;

/// Renders a 3D scene into an image buffer of specified width and height.
pub fn render(scene: &Scene, width: usize, height: usize, num_threads: usize) -> ImageBuffer {
    let mut image = ImageBuffer::new(width, height);

    #[cfg(not(target_arch = "wasm32"))]
    {
        let threads = num_threads.max(1).min(height);
        if threads > 1 {
            let rows_per_thread = (height + threads - 1) / threads;

            std::thread::scope(|s| {
                let mut handles = Vec::new();
                for thread_idx in 0..threads {
                    let start_row = thread_idx * rows_per_thread;
                    let end_row = (start_row + rows_per_thread).min(height);
                    if start_row >= end_row {
                        continue;
                    }

                    let handle = s.spawn(move || {
                        let mut chunk = Vec::with_capacity((end_row - start_row) * width);
                        for y in start_row..end_row {
                            for x in 0..width {
                                let ray = scene.camera.ray_for_pixel(
                                    x as f64,
                                    y as f64,
                                    width as f64,
                                    height as f64,
                                );
                                let color = scene.trace_ray(&ray);
                                chunk.push((x, y, color));
                            }
                        }
                        chunk
                    });
                    handles.push(handle);
                }

                for handle in handles {
                    let chunk = handle.join().unwrap();
                    for (x, y, color) in chunk {
                        image.set_pixel(x, y, color);
                    }
                }
            });

            return image;
        }
    }

    // Sequential fallback for single-thread / wasm
    let _ = num_threads;
    for y in 0..height {
        for x in 0..width {
            let ray = scene.camera.ray_for_pixel(
                x as f64,
                y as f64,
                width as f64,
                height as f64,
            );
            let color = scene.trace_ray(&ray);
            image.set_pixel(x, y, color);
        }
    }

    image
}
