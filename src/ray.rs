use crate::vector3::Vector3;
use crate::texture::Material;

#[derive(Debug, Clone, Copy)]
pub struct Ray {
    pub origin: Vector3,
    pub direction: Vector3,
}

impl Ray {
    pub fn new(origin: Vector3, direction: Vector3) -> Self {
        Ray { 
            origin, 
            direction: direction.normalize() 
        }
    }

    pub fn at(&self, t: f32) -> Vector3 {
        self.origin + self.direction * t
    }
}

#[derive(Debug, Clone)]
pub struct HitRecord {
    pub point: Vector3,
    pub normal: Vector3,
    pub t: f32,
    pub front_face: bool,
    pub material_color: Vector3,
    pub material: Option<Material>, // Complete material information for enhanced rendering
}

impl HitRecord {
    // Original constructor for backward compatibility
    pub fn new(point: Vector3, normal: Vector3, t: f32, material_color: Vector3) -> Self {
        HitRecord {
            point,
            normal,
            t,
            front_face: true,
            material_color,
            material: None,
        }
    }

    // Enhanced constructor with complete material information
    pub fn new_enhanced(point: Vector3, normal: Vector3, t: f32, material_color: Vector3, material: Material) -> Self {
        HitRecord {
            point,
            normal,
            t,
            front_face: true,
            material_color,
            material: Some(material),
        }
    }

    pub fn set_face_normal(&mut self, ray: &Ray, outward_normal: Vector3) {
        self.front_face = ray.direction.dot(outward_normal) < 0.0;
        self.normal = if self.front_face { 
            outward_normal 
        } else { 
            -outward_normal 
        };
    }

    // Helper methods to access material properties
    pub fn get_albedo(&self) -> Vector3 {
        if let Some(ref material) = self.material {
            material.albedo
        } else {
            self.material_color
        }
    }

    pub fn get_specular(&self) -> Vector3 {
        if let Some(ref material) = self.material {
            material.get_specular_color()
        } else {
            Vector3::new(0.1, 0.1, 0.1) // Default low specular
        }
    }

    pub fn get_transparency(&self) -> f32 {
        if let Some(ref material) = self.material {
            material.transparency
        } else {
            0.0
        }
    }

    pub fn get_reflectivity(&self) -> f32 {
        if let Some(ref material) = self.material {
            material.get_effective_reflectivity()
        } else {
            0.0
        }
    }

    pub fn get_roughness(&self) -> f32 {
        if let Some(ref material) = self.material {
            material.roughness
        } else {
            0.8 // Default rough surface
        }
    }

    pub fn get_metallic(&self) -> f32 {
        if let Some(ref material) = self.material {
            material.metallic
        } else {
            0.0 // Default non-metallic
        }
    }

    pub fn is_transparent(&self) -> bool {
        self.get_transparency() > 0.0
    }

    pub fn is_reflective(&self) -> bool {
        self.get_reflectivity() > 0.01
    }
}