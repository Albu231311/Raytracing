// src/main.rs
mod vector3;
mod ray;
mod camera;
mod cube;
mod light;
mod raytracer;
mod texture;
mod block; // Block system
mod world; // New world system

use raylib::prelude::*;
use raytracer::RayTracer;
use std::f32::consts::PI;

const WINDOW_WIDTH: i32 = 800;
const WINDOW_HEIGHT: i32 = 600;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Minecraft Diorama Ray Tracer - Multiple Blocks")
        .build();

    rl.set_target_fps(60);

    // Create mutable raytracer with block system
    let mut raytracer = match RayTracer::new(WINDOW_WIDTH as u32, WINDOW_HEIGHT as u32) {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("Failed to initialize raytracer: {}", e);
            eprintln!("Make sure you have the following texture files in your project root:");
            eprintln!("  - dirt_texture.jpg");
            eprintln!("  - stone_texture.png");
            eprintln!("  - wood_texture.jpg");
            eprintln!("  - tree_texture.jpg");
            eprintln!("  - iron_texture.jpg");
            return;
        }
    };
    
    // Camera movement parameters
    let rotation_speed = PI / 100.0;
    let move_speed = 0.1;
    
    // Initial render
    let mut pixel_data = raytracer.render();
    let mut needs_rerender = false;
    
    // Create texture from initial render
    let image = Image::gen_image_color(WINDOW_WIDTH, WINDOW_HEIGHT, Color::BLACK);
    unsafe {
        let image_data = std::slice::from_raw_parts_mut(
            image.data as *mut u8,
            (WINDOW_WIDTH * WINDOW_HEIGHT * 4) as usize,
        );
        image_data.copy_from_slice(&pixel_data);
    }
    let mut texture = rl.load_texture_from_image(&thread, &image).expect("Failed to create texture");

    while !rl.window_should_close() {
        // Handle camera controls
        let mut camera_moved = false;

        // Orbital controls (arrow keys)
        if rl.is_key_down(KeyboardKey::KEY_LEFT) {
            raytracer.camera.orbit(rotation_speed, 0.0);
            camera_moved = true;
        }
        if rl.is_key_down(KeyboardKey::KEY_RIGHT) {
            raytracer.camera.orbit(-rotation_speed, 0.0);
            camera_moved = true;
        }
        if rl.is_key_down(KeyboardKey::KEY_UP) {
            raytracer.camera.orbit(0.0, -rotation_speed);
            camera_moved = true;
        }
        if rl.is_key_down(KeyboardKey::KEY_DOWN) {
            raytracer.camera.orbit(0.0, rotation_speed);
            camera_moved = true;
        }

        // Movement controls (WASD)
        if rl.is_key_down(KeyboardKey::KEY_W) {
            raytracer.camera.move_forward(move_speed);
            camera_moved = true;
        }
        if rl.is_key_down(KeyboardKey::KEY_S) {
            raytracer.camera.move_forward(-move_speed);
            camera_moved = true;
        }
        if rl.is_key_down(KeyboardKey::KEY_A) {
            raytracer.camera.move_right(-move_speed);
            camera_moved = true;
        }
        if rl.is_key_down(KeyboardKey::KEY_D) {
            raytracer.camera.move_right(move_speed);
            camera_moved = true;
        }

        // Re-render if camera moved
        if camera_moved {
            needs_rerender = true;
        }

        // Render only if needed
        if needs_rerender {
            println!("Re-rendering scene with multiple blocks...");
            let start_time = std::time::Instant::now();
            
            pixel_data = raytracer.render();
            
            let render_time = start_time.elapsed();
            println!("Rendered {} blocks in {:.3}s", 
                     raytracer.scene.blocks.len(), 
                     render_time.as_secs_f32());

            // Update texture
            unsafe {
                let image_data = std::slice::from_raw_parts_mut(
                    image.data as *mut u8,
                    (WINDOW_WIDTH * WINDOW_HEIGHT * 4) as usize,
                );
                image_data.copy_from_slice(&pixel_data);
            }
            
            // Reload texture
            texture = rl.load_texture_from_image(&thread, &image).expect("Failed to update texture");
            
            needs_rerender = false;
        }

        // Draw
        let mut d = rl.begin_drawing(&thread);
        
        d.clear_background(Color::BLACK);
        d.draw_texture(&texture, 0, 0, Color::WHITE);
    }
    
}