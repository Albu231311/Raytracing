// src/texture.rs - Sistema expandido con propiedades físicas
use crate::vector3::Vector3;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub data: Vec<Vector3>, // RGB values as Vector3
}

impl Texture {
    // Create a solid color texture (fallback)
    pub fn solid_color(color: Vector3) -> Self {
        Texture {
            width: 1,
            height: 1,
            data: vec![color],
        }
    }

    // Load texture from image file
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        use image::io::Reader as ImageReader;
        
        let img = ImageReader::open(path)?.decode()?;
        let rgb_img = img.to_rgb8();
        let (width, height) = rgb_img.dimensions();
        
        let mut data = Vec::with_capacity((width * height) as usize);
        
        for pixel in rgb_img.pixels() {
            let r = pixel[0] as f32 / 255.0;
            let g = pixel[1] as f32 / 255.0;
            let b = pixel[2] as f32 / 255.0;
            data.push(Vector3::new(r, g, b));
        }
        
        Ok(Texture {
            width,
            height,
            data,
        })
    }

    // Sample the texture at UV coordinates (u, v should be in [0, 1])
    pub fn sample(&self, u: f32, v: f32) -> Vector3 {
        // Wrap UV coordinates
        let u = u.fract().abs();
        let v = v.fract().abs();

        // Convert to pixel coordinates
        let x = (u * (self.width - 1) as f32) as usize;
        let y = (v * (self.height - 1) as f32) as usize;

        // Ensure we don't go out of bounds
        let x = x.min(self.width as usize - 1);
        let y = y.min(self.height as usize - 1);

        let index = y * self.width as usize + x;
        self.data.get(index).copied().unwrap_or(Vector3::new(1.0, 0.0, 1.0)) // Magenta for errors
    }
}

// Enhanced Material structure with complete physical properties
#[derive(Debug, Clone)]
pub struct Material {
    pub texture: Option<Texture>,
    pub albedo: Vector3,        // Base color/diffuse reflectance
    pub specular: Vector3,      // Specular reflectance color
    pub transparency: f32,      // 0.0 = opaque, 1.0 = fully transparent
    pub reflectivity: f32,      // Mirror-like reflection strength (0.0 to 1.0)
    pub roughness: f32,         // Surface roughness (0.0 = mirror, 1.0 = completely rough)
    pub metallic: f32,          // Metallic property (0.0 = dielectric, 1.0 = metallic)
}

impl Material {
    // Create a material with complete physical properties
    pub fn new_physical_material(
        texture: Option<Texture>, 
        albedo: Vector3,
        specular: Vector3, 
        transparency: f32, 
        reflectivity: f32,
        roughness: f32,
        metallic: f32
    ) -> Self {
        Material {
            texture,
            albedo,
            specular,
            transparency,
            reflectivity,
            roughness,
            metallic,
        }
    }

    // Legacy constructor for backward compatibility
    pub fn with_texture(texture: Texture) -> Self {
        Material {
            texture: Some(texture),
            albedo: Vector3::new(0.8, 0.8, 0.8),
            specular: Vector3::new(0.2, 0.2, 0.2),
            transparency: 0.0,
            reflectivity: 0.1,
            roughness: 0.8,
            metallic: 0.0,
        }
    }

    pub fn solid_color(color: Vector3) -> Self {
        Material {
            texture: None,
            albedo: color,
            specular: Vector3::new(0.1, 0.1, 0.1),
            transparency: 0.0,
            reflectivity: 0.05,
            roughness: 0.9,
            metallic: 0.0,
        }
    }

    pub fn get_color_at(&self, u: f32, v: f32) -> Vector3 {
        if let Some(ref texture) = self.texture {
            let texture_color = texture.sample(u, v);
            // Blend texture with albedo
            Vector3::new(
                texture_color.x * self.albedo.x,
                texture_color.y * self.albedo.y,
                texture_color.z * self.albedo.z,
            )
        } else {
            self.albedo
        }
    }

    // Calculate specular reflection color
    pub fn get_specular_color(&self) -> Vector3 {
        self.specular
    }

    // Check if material has transparency
    pub fn is_transparent(&self) -> bool {
        self.transparency > 0.0
    }

    // Check if material is reflective
    pub fn is_reflective(&self) -> bool {
        self.reflectivity > 0.0
    }

    // Get effective reflectivity based on roughness
    pub fn get_effective_reflectivity(&self) -> f32 {
        self.reflectivity * (1.0 - self.roughness * 0.8)
    }
}