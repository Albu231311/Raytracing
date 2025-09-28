// src/block.rs - Sistema expandido con 5 materiales únicos
use crate::vector3::Vector3;
use crate::texture::{Texture, Material};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockType {
    Dirt,
    Stone,
    Wood,    // Tronco
    Leaves,  // Hojas del árbol
    Iron,
    Grass,   // Pasto (bloque de tierra con pasto encima)
    Lava,    // Lava
}

pub struct BlockManager {
    materials: HashMap<BlockType, Material>,
}

impl BlockManager {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut materials = HashMap::new();

        // Load textures for each block type with unique physical properties
        println!("Loading block textures with enhanced material properties...");
        
        // 1. DIRT MATERIAL - Rough organic material
        let dirt_material = match Texture::from_file("dirt_texture.jpg") {
            Ok(texture) => {
                println!("✓ Dirt texture loaded - Rough organic material");
                Material::new_physical_material(
                    Some(texture),
                    Vector3::new(0.6, 0.4, 0.2),    // Brown albedo
                    Vector3::new(0.05, 0.03, 0.02), // Very low, warm specular
                    0.0,                             // Opaque
                    0.02,                            // Almost no reflectivity
                    0.95,                            // Very rough surface
                    0.0                              // Non-metallic
                )
            },
            Err(e) => {
                println!("⚠ Could not load dirt texture: {}", e);
                println!("Using brown fallback with dirt properties");
                Material::new_physical_material(
                    None,
                    Vector3::new(0.6, 0.4, 0.2),
                    Vector3::new(0.05, 0.03, 0.02),
                    0.0, 0.02, 0.95, 0.0
                )
            }
        };
        materials.insert(BlockType::Dirt, dirt_material);

        // 2. STONE MATERIAL - Hard mineral surface
        let stone_material = match Texture::from_file("stone_texture.png") {
            Ok(texture) => {
                println!("✓ Stone texture loaded - Hard mineral surface");
                Material::new_physical_material(
                    Some(texture),
                    Vector3::new(0.5, 0.5, 0.5),    // Gray albedo
                    Vector3::new(0.15, 0.15, 0.15), // Low specular
                    0.0,                             // Opaque
                    0.08,                            // Low reflectivity
                    0.8,                             // Rough but harder than dirt
                    0.0                              // Non-metallic
                )
            },
            Err(e) => {
                println!("⚠ Could not load stone texture: {}", e);
                println!("Using gray fallback with stone properties");
                Material::new_physical_material(
                    None,
                    Vector3::new(0.5, 0.5, 0.5),
                    Vector3::new(0.15, 0.15, 0.15),
                    0.0, 0.08, 0.8, 0.0
                )
            }
        };
        materials.insert(BlockType::Stone, stone_material);

        // 3. WOOD MATERIAL - Organic, semi-smooth
        let wood_material = match Texture::from_file("wood_texture.jpg") {
            Ok(texture) => {
                println!("✓ Wood texture loaded - Organic fibrous material");
                Material::new_physical_material(
                    Some(texture),
                    Vector3::new(0.4, 0.25, 0.1),   // Dark brown albedo
                    Vector3::new(0.1, 0.07, 0.03),  // Warm, low specular
                    0.0,                             // Opaque
                    0.05,                            // Very low reflectivity
                    0.7,                             // Moderately rough
                    0.0                              // Non-metallic
                )
            },
            Err(e) => {
                println!("⚠ Could not load wood texture: {}", e);
                println!("Using brown fallback with wood properties");
                Material::new_physical_material(
                    None,
                    Vector3::new(0.4, 0.25, 0.1),
                    Vector3::new(0.1, 0.07, 0.03),
                    0.0, 0.05, 0.7, 0.0
                )
            }
        };
        materials.insert(BlockType::Wood, wood_material);

        // 4. IRON MATERIAL - Metallic, reflective
        let iron_material = match Texture::from_file("iron_texture.jpg") {
            Ok(texture) => {
                println!("✓ Iron texture loaded - Metallic reflective surface");
                Material::new_physical_material(
                    Some(texture),
                    Vector3::new(0.3, 0.3, 0.35),   // Metallic gray albedo
                    Vector3::new(0.8, 0.8, 0.9),    // High bluish specular
                    0.0,                             // Opaque
                    0.6,                             // High reflectivity
                    0.3,                             // Low roughness (shiny)
                    0.9                              // Highly metallic
                )
            },
            Err(e) => {
                println!("⚠ Could not load iron texture: {}", e);
                println!("Using metallic gray fallback with iron properties");
                Material::new_physical_material(
                    None,
                    Vector3::new(0.3, 0.3, 0.35),
                    Vector3::new(0.8, 0.8, 0.9),
                    0.0, 0.6, 0.3, 0.9
                )
            }
        };
        materials.insert(BlockType::Iron, iron_material);

        // 5. LAVA MATERIAL - Emissive, hot, semi-transparent
        let lava_material = match Texture::from_file("lava_texture.jpg") {
            Ok(texture) => {
                println!("✓ Lava texture loaded - Hot emissive material");
                Material::new_physical_material(
                    Some(texture),
                    Vector3::new(1.0, 0.3, 0.0),    // Bright orange albedo
                    Vector3::new(1.0, 0.5, 0.1),    // Hot orange specular
                    0.3,                             // Partially transparent
                    0.2,                             // Moderate reflectivity
                    0.4,                             // Medium roughness
                    0.0                              // Non-metallic (molten rock)
                )
            },
            Err(e) => {
                println!("⚠ Could not load lava texture: {}", e);
                println!("Using bright orange fallback with lava properties");
                Material::new_physical_material(
                    None,
                    Vector3::new(1.0, 0.3, 0.0),
                    Vector3::new(1.0, 0.5, 0.1),
                    0.3, 0.2, 0.4, 0.0
                )
            }
        };
        materials.insert(BlockType::Lava, lava_material);

        // 6. LEAVES MATERIAL - Translucent organic
        let leaves_material = match Texture::from_file("tree_texture.jpg") {
            Ok(texture) => {
                println!("✓ Leaves texture loaded - Translucent organic foliage");
                Material::new_physical_material(
                    Some(texture),
                    Vector3::new(0.2, 0.6, 0.2),    // Green albedo
                    Vector3::new(0.05, 0.1, 0.05),  // Low green specular
                    0.1,                             // Slightly transparent (light filtering)
                    0.03,                            // Very low reflectivity
                    0.9,                             // Very rough surface
                    0.0                              // Non-metallic
                )
            },
            Err(e) => {
                println!("⚠ Could not load leaves texture: {}", e);
                println!("Using green fallback with leaves properties");
                Material::new_physical_material(
                    None,
                    Vector3::new(0.2, 0.6, 0.2),
                    Vector3::new(0.05, 0.1, 0.05),
                    0.1, 0.03, 0.9, 0.0
                )
            }
        };
        materials.insert(BlockType::Leaves, leaves_material);

        // 7. GRASS MATERIAL - Living organic surface (top of grass blocks)
        let grass_material = match Texture::from_file("grass_texture.jpg") {
            Ok(texture) => {
                println!("✓ Grass texture loaded - Living organic surface");
                Material::new_physical_material(
                    Some(texture),
                    Vector3::new(0.3, 0.8, 0.3),    // Bright green albedo
                    Vector3::new(0.1, 0.2, 0.1),    // Low green specular
                    0.0,                             // Opaque
                    0.04,                            // Very low reflectivity
                    0.85,                            // High roughness
                    0.0                              // Non-metallic
                )
            },
            Err(_) => {
                println!("⚠ No grass texture found, using bright green fallback with grass properties");
                Material::new_physical_material(
                    None,
                    Vector3::new(0.3, 0.8, 0.3),
                    Vector3::new(0.1, 0.2, 0.1),
                    0.0, 0.04, 0.85, 0.0
                )
            }
        };
        materials.insert(BlockType::Grass, grass_material);
        
        Ok(BlockManager { materials })
    }

    pub fn get_material(&self, block_type: BlockType) -> &Material {
        self.materials.get(&block_type)
            .expect("Block type should have been initialized")
    }

    pub fn get_all_types() -> Vec<BlockType> {
        vec![
            BlockType::Dirt,
            BlockType::Stone,
            BlockType::Wood,
            BlockType::Leaves,
            BlockType::Iron,
            BlockType::Grass,
            BlockType::Lava,
        ]
    }
}

impl BlockType {
    pub fn name(&self) -> &'static str {
        match self {
            BlockType::Dirt => "Dirt (Rough Organic)",
            BlockType::Stone => "Stone (Hard Mineral)", 
            BlockType::Wood => "Wood (Fibrous Organic)",
            BlockType::Leaves => "Leaves (Translucent Foliage)",
            BlockType::Iron => "Iron (Metallic Surface)",
            BlockType::Grass => "Grass (Living Surface)",
            BlockType::Lava => "Lava (Hot Emissive)",
        }
    }

    // Get material properties description for debugging
    pub fn get_properties_description(&self) -> &'static str {
        match self {
            BlockType::Dirt => "Roughness: 0.95, Reflectivity: 0.02, Non-metallic",
            BlockType::Stone => "Roughness: 0.8, Reflectivity: 0.08, Non-metallic",
            BlockType::Wood => "Roughness: 0.7, Reflectivity: 0.05, Non-metallic", 
            BlockType::Leaves => "Transparency: 0.1, Roughness: 0.9, Non-metallic",
            BlockType::Iron => "Roughness: 0.3, Reflectivity: 0.6, Metallic: 0.9",
            BlockType::Grass => "Roughness: 0.85, Reflectivity: 0.04, Non-metallic",
            BlockType::Lava => "Transparency: 0.3, Reflectivity: 0.2, Hot emissive",
        }
    }
}