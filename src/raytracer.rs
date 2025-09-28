// src/raytracer.rs
use crate::vector3::Vector3;
use crate::ray::{Ray, HitRecord};
use crate::camera::Camera;
use crate::cube::{Cube, MultiFaceCube, Plane};
use crate::light::{DirectionalLight, AmbientLight};
use crate::block::{BlockManager, BlockType};
use crate::world::World;

pub struct Scene {
    pub blocks: Vec<Cube>,  // Regular blocks with single texture
    pub grass_blocks: Vec<MultiFaceCube>,  // Grass blocks with different textures per face
    pub ground: Plane,
    pub directional_light: DirectionalLight,
    pub ambient_light: AmbientLight,
    pub background_color: Vector3,
    pub block_manager: BlockManager,
}

impl Scene {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // Initialize block manager with all textures
        let block_manager = BlockManager::new()?;

        // Create world with increased height to accommodate elevated surface
        let mut world = World::new(10, 32, 10); // height increased to 32 for surface at y=20
        world.generate_surface_layer();

        // Convert world to actual cube objects
        let (blocks, grass_blocks) = world.generate_cubes(&block_manager);

        println!("Scene created with {} regular blocks and {} grass blocks", 
                 blocks.len(), grass_blocks.len());

        Ok(Scene {
            blocks,
            grass_blocks,
            ground: Plane::new(
                Vector3::new(-2.0, -10.0, -2.0),  // Ground plane much lower, out of view
                Vector3::new(0.0, 1.0, 0.0),
                Vector3::new(0.65, 0.7, 0.45), // Olive green ground
            ),
            directional_light: DirectionalLight::new(
                Vector3::new(1.0, -1.5, -1.0), // Light direction
                Vector3::new(1.0, 1.0, 1.0),
                0.7, // Light intensity
            ),
            ambient_light: AmbientLight::new(
                Vector3::new(1.0, 1.0, 1.0),
                0.3, // Ambient intensity
            ),
            background_color: Vector3::new(0.7, 0.8, 0.9), // Sky blue background
            block_manager,
        })
    }

    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let mut closest_hit: Option<HitRecord> = None;
        let mut closest_t = t_max;

        // Check intersection with regular blocks
        for block in &self.blocks {
            if let Some(hit) = block.hit(ray, t_min, closest_t) {
                closest_t = hit.t;
                closest_hit = Some(hit);
            }
        }

        // Check intersection with grass blocks (multi-face cubes)
        for grass_block in &self.grass_blocks {
            if let Some(hit) = grass_block.hit(ray, t_min, closest_t) {
                closest_t = hit.t;
                closest_hit = Some(hit);
            }
        }

        // Check ground intersection
        if let Some(hit) = self.ground.hit(ray, t_min, closest_t) {
            closest_t = hit.t;
            closest_hit = Some(hit);
        }

        closest_hit
    }

    fn is_in_shadow(&self, point: Vector3, light_direction: Vector3) -> bool {
        let shadow_ray = Ray::new(point + light_direction * 0.001, light_direction);
        
        // Check if shadow ray hits any regular block
        for block in &self.blocks {
            if let Some(_) = block.hit(&shadow_ray, 0.001, f32::INFINITY) {
                return true;
            }
        }

        // Check if shadow ray hits any grass block
        for grass_block in &self.grass_blocks {
            if let Some(_) = grass_block.hit(&shadow_ray, 0.001, f32::INFINITY) {
                return true;
            }
        }

        false
    }

    fn calculate_lighting(&self, hit: &HitRecord) -> Vector3 {
        let ambient = self.ambient_light.calculate_ambient(hit.material_color);
        
        let in_shadow = self.is_in_shadow(hit.point, self.directional_light.direction);
        
        let diffuse = if in_shadow {
            self.directional_light.calculate_diffuse(hit.normal, hit.material_color) * 0.2
        } else {
            self.directional_light.calculate_diffuse(hit.normal, hit.material_color)
        };

        ambient + diffuse
    }
}

pub struct RayTracer {
    pub width: u32,
    pub height: u32,
    pub camera: Camera,
    pub scene: Scene,
}

impl RayTracer {
    pub fn new(width: u32, height: u32) -> Result<Self, Box<dyn std::error::Error>> {
        let aspect_ratio = width as f32 / height as f32;
        
        // Position camera to view the elevated diorama from ground level
        let camera = Camera::new(
            Vector3::new(-15.0, 28.5, 13.8),
            //(-10.6,23.7,16.2)   // Camera very low at y=3
            Vector3::new(4.0, 18.0, 4.0),    // Look up toward the surface
            Vector3::new(0.0, 1.0, 0.0),
            60.0, // Even wider field of view
            aspect_ratio,
        );

        let scene = Scene::new()?;

        Ok(RayTracer {
            width,
            height,
            camera,
            scene,
        })
    }

    pub fn trace_ray(&self, ray: &Ray) -> Vector3 {
        if let Some(hit) = self.scene.hit(ray, 0.001, f32::INFINITY) {
            self.scene.calculate_lighting(&hit)
        } else {
            self.scene.background_color
        }
    }

    pub fn render(&self) -> Vec<u8> {
        let mut pixels = vec![0u8; (self.width * self.height * 4) as usize];
        
        for y in 0..self.height {
            for x in 0..self.width {
                let u = x as f32 / (self.width - 1) as f32;
                let v = (self.height - 1 - y) as f32 / (self.height - 1) as f32;
                
                let ray = self.camera.get_ray(u, v);
                let color = self.trace_ray(&ray);
                
                let r = (color.x.min(1.0).max(0.0) * 255.0) as u8;
                let g = (color.y.min(1.0).max(0.0) * 255.0) as u8;
                let b = (color.z.min(1.0).max(0.0) * 255.0) as u8;
                
                let pixel_index = ((y * self.width + x) * 4) as usize;
                pixels[pixel_index] = r;
                pixels[pixel_index + 1] = g;
                pixels[pixel_index + 2] = b;
                pixels[pixel_index + 3] = 255;
            }
        }
        
        pixels
    }
}