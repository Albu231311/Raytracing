// src/world.rs
use crate::vector3::Vector3;
use crate::block::BlockType;
use crate::cube::Cube;

#[derive(Debug, Clone)]
pub struct World {
    pub blocks: Vec<Vec<Vec<Option<BlockType>>>>, // [x][y][z]
    pub width: usize,
    pub height: usize,
    pub depth: usize,
}

impl World {
    pub fn new(width: usize, height: usize, depth: usize) -> Self {
        // Initialize empty world filled with None
        let blocks = vec![vec![vec![None; depth]; height]; width];
        
        World {
            blocks,
            width,
            height,
            depth,
        }
    }

    pub fn set_block(&mut self, x: usize, y: usize, z: usize, block_type: BlockType) {
        if x < self.width && y < self.height && z < self.depth {
            self.blocks[x][y][z] = Some(block_type);
        }
    }

    pub fn get_block(&self, x: usize, y: usize, z: usize) -> Option<BlockType> {
        if x < self.width && y < self.height && z < self.depth {
            self.blocks[x][y][z]
        } else {
            None
        }
    }

    /// Generate the Minecraft diorama - simple surface only
    pub fn generate_surface_layer(&mut self) {
        let surface_level = 20; // El césped estará en y=20 (corregido)
        
        // Create grass at surface level
        for x in 0..self.width {
            for z in 0..self.depth {
                self.set_block(x, surface_level, z, BlockType::Grass);
            }
        }

        // Create the large hill/pyramid in the back-left corner
        self.create_pyramid(surface_level);

        // Create the tree in the center-right area
        self.create_tree(6, 3, surface_level);

        println!("Simple Minecraft diorama generated - surface level {} with tree and pyramid", surface_level);
        /* 
        //y= 0
        self.set_block(4,0,4, BlockType::Stone);

        //y= 1
        self.set_block(4,1,4, BlockType::Stone);
        self.set_block(3,1,3, BlockType::Stone);
        self.set_block(4,1,3, BlockType::Stone);
        self.set_block(5,1,3, BlockType::Stone);
        self.set_block(5,1,4, BlockType::Stone);
        self.set_block(5,1,5, BlockType::Stone);
        self.set_block(3,1,4, BlockType::Stone);
        self.set_block(3,1,5, BlockType::Stone);
        self.set_block(4,1,5, BlockType::Stone);

        //y=2
        self.set_block(4,2,4, BlockType::Stone);
        self.set_block(3,2,3, BlockType::Stone);
        self.set_block(4,2,3, BlockType::Stone);
        self.set_block(5,2,3, BlockType::Stone);
        self.set_block(5,2,4, BlockType::Stone);
        self.set_block(5,2,5, BlockType::Stone);
        self.set_block(3,2,4, BlockType::Stone);
        self.set_block(3,2,5, BlockType::Stone);
        self.set_block(4,2,5, BlockType::Stone);
        self.set_block(2,2,2, BlockType::Stone);
        self.set_block(3,2,2, BlockType::Stone);
        self.set_block(4,2,2, BlockType::Stone);
        self.set_block(5,2,2, BlockType::Stone);
        self.set_block(5,2,2, BlockType::Stone);
        self.set_block(2,2,3, BlockType::Stone);
        self.set_block(2,2,4, BlockType::Stone);
        self.set_block(2,2,5, BlockType::Stone);
        self.set_block(2,2,6, BlockType::Stone);
        self.set_block(3,2,6, BlockType::Stone);
        self.set_block(4,2,6, BlockType::Stone);
        self.set_block(5,2,6, BlockType::Stone);
        self.set_block(6,2,6, BlockType::Stone);
        self.set_block(6,2,3, BlockType::Stone);
        self.set_block(6,2,3, BlockType::Stone);
        self.set_block(6,2,4, BlockType::Stone);
        self.set_block(6,2,5, BlockType::Stone);
        self.set_block(6,2,2, BlockType::Stone);

        //y=3
        self.set_block(4,3,4, BlockType::Stone);
        self.set_block(3,3,3, BlockType::Stone);
        self.set_block(4,3,3, BlockType::Stone);
        self.set_block(5,3,3, BlockType::Stone);
        self.set_block(5,3,4, BlockType::Stone);
        self.set_block(5,3,5, BlockType::Stone);
        self.set_block(3,3,4, BlockType::Stone);
        self.set_block(3,3,5, BlockType::Stone);
        self.set_block(4,3,5, BlockType::Stone);
        self.set_block(2,3,2, BlockType::Stone);
        self.set_block(3,3,2, BlockType::Stone);
        self.set_block(4,3,2, BlockType::Stone);
        self.set_block(5,3,2, BlockType::Stone);
        self.set_block(5,3,2, BlockType::Stone);
        self.set_block(2,3,3, BlockType::Stone);
        self.set_block(2,3,4, BlockType::Stone);
        self.set_block(2,3,5, BlockType::Stone);
        self.set_block(2,3,6, BlockType::Stone);
        self.set_block(3,3,6, BlockType::Stone);
        self.set_block(4,3,6, BlockType::Stone);
        self.set_block(5,3,6, BlockType::Stone);
        self.set_block(6,3,6, BlockType::Stone);
        self.set_block(6,3,3, BlockType::Stone);
        self.set_block(6,3,3, BlockType::Stone);
        self.set_block(6,3,4, BlockType::Stone);
        self.set_block(6,3,5, BlockType::Stone);
        self.set_block(6,3,2, BlockType::Stone);

        self.set_block(1,3,1, BlockType::Stone);
        self.set_block(1,3,2, BlockType::Stone);
        self.set_block(1,3,3, BlockType::Stone);
        self.set_block(1,3,4, BlockType::Stone);
        self.set_block(1,3,5, BlockType::Stone);
        self.set_block(1,3,6, BlockType::Stone);
        self.set_block(1,3,7, BlockType::Stone);
        self.set_block(2,3,1, BlockType::Stone);
        self.set_block(3,3,1, BlockType::Stone);
        self.set_block(4,3,1, BlockType::Stone);
        self.set_block(5,3,1, BlockType::Stone);
        self.set_block(6,3,1, BlockType::Stone);
        self.set_block(7,3,1, BlockType::Stone);
        self.set_block(7,3,2, BlockType::Stone);
        self.set_block(7,3,3, BlockType::Stone);
        self.set_block(7,3,4, BlockType::Stone);
        self.set_block(7,3,5, BlockType::Stone);
        self.set_block(7,3,6, BlockType::Stone);
        self.set_block(7,3,7, BlockType::Stone);
        self.set_block(2,3,7, BlockType::Stone);
        self.set_block(3,3,7, BlockType::Stone);
        self.set_block(4,3,7, BlockType::Stone);
        self.set_block(5,3,7, BlockType::Stone);
        self.set_block(6,3,7, BlockType::Stone);

        //y = 4
        self.set_block(4,4,4, BlockType::Stone);
        self.set_block(3,4,3, BlockType::Stone);
        self.set_block(4,4,3, BlockType::Stone);
        self.set_block(5,4,3, BlockType::Stone);
        self.set_block(5,4,4, BlockType::Stone);
        self.set_block(5,4,5, BlockType::Stone);
        self.set_block(3,4,4, BlockType::Stone);
        self.set_block(3,4,5, BlockType::Stone);
        self.set_block(4,4,5, BlockType::Stone);
        self.set_block(2,4,2, BlockType::Stone);
        self.set_block(3,4,2, BlockType::Stone);
        self.set_block(4,4,2, BlockType::Stone);
        self.set_block(5,4,2, BlockType::Stone);
        self.set_block(5,4,2, BlockType::Stone);
        self.set_block(2,4,3, BlockType::Stone);
        self.set_block(2,4,4, BlockType::Stone);
        self.set_block(2,4,5, BlockType::Stone);
        self.set_block(2,4,6, BlockType::Stone);
        self.set_block(3,4,6, BlockType::Stone);
        self.set_block(4,4,6, BlockType::Stone);
        self.set_block(5,4,6, BlockType::Stone);
        self.set_block(6,4,6, BlockType::Stone);
        self.set_block(6,4,3, BlockType::Stone);
        self.set_block(6,4,3, BlockType::Stone);
        self.set_block(6,4,4, BlockType::Stone);
        self.set_block(6,4,5, BlockType::Stone);
        self.set_block(6,4,2, BlockType::Stone);

        self.set_block(1,4,1, BlockType::Stone);
        self.set_block(1,4,2, BlockType::Stone);
        self.set_block(1,4,3, BlockType::Stone);
        self.set_block(1,4,4, BlockType::Stone);
        self.set_block(1,4,5, BlockType::Stone);
        self.set_block(1,4,6, BlockType::Stone);
        self.set_block(1,4,7, BlockType::Stone);
        self.set_block(2,4,1, BlockType::Stone);
        self.set_block(3,4,1, BlockType::Stone);
        self.set_block(4,4,1, BlockType::Stone);
        self.set_block(5,4,1, BlockType::Stone);
        self.set_block(6,4,1, BlockType::Stone);
        self.set_block(7,4,1, BlockType::Stone);
        self.set_block(7,4,2, BlockType::Stone);
        self.set_block(7,4,3, BlockType::Stone);
        self.set_block(7,4,4, BlockType::Stone);
        self.set_block(7,4,5, BlockType::Stone);
        self.set_block(7,4,6, BlockType::Stone);
        self.set_block(7,4,7, BlockType::Stone);
        self.set_block(2,4,7, BlockType::Stone);
        self.set_block(3,4,7, BlockType::Stone);
        self.set_block(4,4,7, BlockType::Stone);
        self.set_block(5,4,7, BlockType::Stone);
        self.set_block(6,4,7, BlockType::Stone);

        self.set_block(0,4,0, BlockType::Stone);
        self.set_block(1,4,0, BlockType::Stone);
        self.set_block(2,4,0, BlockType::Stone);
        self.set_block(3,4,0, BlockType::Stone);
        self.set_block(4,4,0, BlockType::Stone);
        self.set_block(5,4,0, BlockType::Stone);
        self.set_block(6,4,0, BlockType::Stone);
        self.set_block(7,4,0, BlockType::Stone);
        self.set_block(8,4,0, BlockType::Stone);

        self.set_block(0,4,1, BlockType::Stone);
        self.set_block(0,4,2, BlockType::Stone);
        self.set_block(0,4,3, BlockType::Stone);
        self.set_block(0,4,4, BlockType::Stone);
        self.set_block(0,4,5, BlockType::Stone);
        self.set_block(0,4,6, BlockType::Stone);
        self.set_block(0,4,7, BlockType::Stone);
        self.set_block(0,4,8, BlockType::Stone);

        self.set_block(1,4,8, BlockType::Stone);
        self.set_block(2,4,8, BlockType::Stone);
        self.set_block(3,4,8, BlockType::Stone);
        self.set_block(4,4,8, BlockType::Stone);
        self.set_block(5,4,8, BlockType::Stone);
        self.set_block(6,4,8, BlockType::Stone);
        self.set_block(7,4,8, BlockType::Stone);
        self.set_block(8,4,8, BlockType::Stone);

        self.set_block(8,4,1, BlockType::Stone);
        self.set_block(8,4,2, BlockType::Stone);
        self.set_block(8,4,3, BlockType::Stone);
        self.set_block(8,4,4, BlockType::Stone);
        self.set_block(8,4,5, BlockType::Stone);
        self.set_block(8,4,6, BlockType::Stone);
        self.set_block(8,4,7, BlockType::Stone);

        */




        //y = 19
        self.set_block(0,19,0, BlockType::Stone);
        self.set_block(1,19,0, BlockType::Stone);
        self.set_block(2,19,0, BlockType::Stone);
        self.set_block(3,19,0, BlockType::Stone);
        self.set_block(4,19,0, BlockType::Stone);
        self.set_block(5,19,0, BlockType::Stone);
        self.set_block(6,19,0, BlockType::Stone);
        self.set_block(7,19,0, BlockType::Stone);
        self.set_block(8,19,0, BlockType::Stone);
        self.set_block(9,19,0, BlockType::Stone);

        self.set_block(9,19,1, BlockType::Stone);
        self.set_block(9,19,2, BlockType::Stone);
        self.set_block(9,19,3, BlockType::Stone);
        self.set_block(9,19,4, BlockType::Stone);
        self.set_block(9,19,5, BlockType::Stone);
        self.set_block(9,19,6, BlockType::Stone);
        self.set_block(9,19,7, BlockType::Stone);
        self.set_block(9,19,8, BlockType::Stone);
        self.set_block(9,19,9, BlockType::Stone);

        self.set_block(0,19,1, BlockType::Stone);
        self.set_block(0,19,2, BlockType::Stone);
        self.set_block(0,19,3, BlockType::Stone);
        self.set_block(0,19,4, BlockType::Stone);
        self.set_block(0,19,5, BlockType::Stone);
        self.set_block(0,19,6, BlockType::Stone);
        self.set_block(0,19,7, BlockType::Stone);
        self.set_block(0,19,8, BlockType::Stone);
        self.set_block(0,19,9, BlockType::Stone);

        self.set_block(1,19,9, BlockType::Stone);
        self.set_block(2,19,9, BlockType::Stone);
        self.set_block(3,19,9, BlockType::Stone);
        self.set_block(4,19,9, BlockType::Stone);
        self.set_block(5,19,9, BlockType::Stone);
        self.set_block(6,19,9, BlockType::Stone);
        self.set_block(7,19,9, BlockType::Stone);
        self.set_block(8,19,9, BlockType::Stone);



        //y=18
        self.set_block(1,18,1, BlockType::Stone);
        self.set_block(1,18,2, BlockType::Stone);
        self.set_block(1,18,3, BlockType::Stone);
        self.set_block(1,18,4, BlockType::Stone);
        self.set_block(1,18,5, BlockType::Stone);
        self.set_block(1,18,6, BlockType::Stone);
        self.set_block(1,18,7, BlockType::Stone);
        self.set_block(1,18,8, BlockType::Stone);

        self.set_block(2,18,8, BlockType::Stone);
        self.set_block(3,18,8, BlockType::Stone);
        self.set_block(4,18,8, BlockType::Stone);
        self.set_block(5,18,8, BlockType::Stone);
        self.set_block(6,18,8, BlockType::Stone);
        self.set_block(7,18,8, BlockType::Stone);
        self.set_block(8,18,8, BlockType::Stone);

        self.set_block(0,18,0, BlockType::Stone);
        self.set_block(1,18,0, BlockType::Stone);
        self.set_block(2,18,0, BlockType::Stone);
        self.set_block(3,18,0, BlockType::Stone);
        self.set_block(4,18,0, BlockType::Stone);
        self.set_block(5,18,0, BlockType::Stone);
        self.set_block(6,18,0, BlockType::Stone);
        self.set_block(7,18,0, BlockType::Stone);
        self.set_block(8,18,0, BlockType::Stone);
        self.set_block(9,18,0, BlockType::Stone);

        self.set_block(9,18,1, BlockType::Stone);
        self.set_block(9,18,2, BlockType::Stone);
        self.set_block(9,18,3, BlockType::Stone);
        self.set_block(9,18,4, BlockType::Stone);
        self.set_block(9,18,5, BlockType::Stone);
        self.set_block(9,18,6, BlockType::Stone);
        self.set_block(9,18,7, BlockType::Stone);
        self.set_block(9,18,8, BlockType::Stone);
        self.set_block(9,18,9, BlockType::Stone);



        //y=17
        self.set_block(2,17,1, BlockType::Stone);
        self.set_block(2,17,2, BlockType::Stone);
        self.set_block(2,17,3, BlockType::Stone);
        self.set_block(2,17,4, BlockType::Stone);
        self.set_block(2,17,5, BlockType::Stone);
        self.set_block(2,17,6, BlockType::Stone);
        self.set_block(2,17,7, BlockType::Stone);

        self.set_block(3,17,7, BlockType::Stone);
        self.set_block(4,17,7, BlockType::Stone);
        self.set_block(5,17,7, BlockType::Stone);
        self.set_block(6,17,7, BlockType::Stone);
        self.set_block(7,17,7, BlockType::Stone);
        self.set_block(8,17,7, BlockType::Stone);

        self.set_block(0,17,0, BlockType::Stone);
        self.set_block(1,17,0, BlockType::Stone);
        self.set_block(2,17,0, BlockType::Stone);
        self.set_block(3,17,0, BlockType::Stone);
        self.set_block(4,17,0, BlockType::Stone);
        self.set_block(5,17,0, BlockType::Stone);
        self.set_block(6,17,0, BlockType::Stone);
        self.set_block(7,17,0, BlockType::Stone);
        self.set_block(8,17,0, BlockType::Stone);
        self.set_block(9,17,0, BlockType::Stone);

        self.set_block(9,17,1, BlockType::Stone);
        self.set_block(9,17,2, BlockType::Stone);
        self.set_block(9,17,3, BlockType::Stone);
        self.set_block(9,17,4, BlockType::Stone);
        self.set_block(9,17,5, BlockType::Stone);
        self.set_block(9,17,6, BlockType::Stone);
        self.set_block(9,17,7, BlockType::Stone);
        self.set_block(9,17,8, BlockType::Stone);
        self.set_block(9,17,9, BlockType::Stone);


        //y=16
        self.set_block(3,16,1, BlockType::Stone);
        self.set_block(3,16,2, BlockType::Stone);
        self.set_block(3,16,3, BlockType::Stone);
        self.set_block(3,16,4, BlockType::Stone);
        self.set_block(3,16,5, BlockType::Stone);
        self.set_block(3,16,6, BlockType::Stone);

        self.set_block(4,16,6, BlockType::Stone);
        self.set_block(5,16,6, BlockType::Stone);
        self.set_block(6,16,6, BlockType::Stone);
        self.set_block(7,16,6, BlockType::Stone);
        self.set_block(8,16,6, BlockType::Stone);

        self.set_block(0,16,0, BlockType::Stone);
        self.set_block(1,16,0, BlockType::Stone);
        self.set_block(2,16,0, BlockType::Stone);
        self.set_block(3,16,0, BlockType::Stone);
        self.set_block(4,16,0, BlockType::Stone);
        self.set_block(5,16,0, BlockType::Stone);
        self.set_block(6,16,0, BlockType::Stone);
        self.set_block(7,16,0, BlockType::Stone);
        self.set_block(8,16,0, BlockType::Stone);
        self.set_block(9,16,0, BlockType::Stone);

        self.set_block(9,16,1, BlockType::Stone);
        self.set_block(9,16,2, BlockType::Stone);
        self.set_block(9,16,3, BlockType::Stone);
        self.set_block(9,16,4, BlockType::Stone);
        self.set_block(9,16,5, BlockType::Stone);
        self.set_block(9,16,6, BlockType::Stone);
        self.set_block(9,16,7, BlockType::Stone);
        self.set_block(9,16,8, BlockType::Stone);
        self.set_block(9,16,9, BlockType::Stone);

        //y=15
        self.set_block(4,15,1, BlockType::Stone);
        self.set_block(4,15,2, BlockType::Stone);
        self.set_block(4,15,3, BlockType::Stone);
        self.set_block(4,15,4, BlockType::Stone);
        self.set_block(4,15,5, BlockType::Stone);

        self.set_block(5,15,5, BlockType::Stone);
        self.set_block(6,15,5, BlockType::Stone);
        self.set_block(7,15,5, BlockType::Stone);
        self.set_block(8,15,5, BlockType::Stone);

        self.set_block(0,15,0, BlockType::Stone);
        self.set_block(1,15,0, BlockType::Stone);
        self.set_block(2,15,0, BlockType::Stone);
        self.set_block(3,15,0, BlockType::Stone);
        self.set_block(4,15,0, BlockType::Stone);
        self.set_block(5,15,0, BlockType::Stone);
        self.set_block(6,15,0, BlockType::Stone);
        self.set_block(7,15,0, BlockType::Stone);
        self.set_block(8,15,0, BlockType::Stone);
        self.set_block(9,15,0, BlockType::Stone);

        self.set_block(9,15,1, BlockType::Stone);
        self.set_block(9,15,2, BlockType::Stone);
        self.set_block(9,15,3, BlockType::Stone);
        self.set_block(9,15,4, BlockType::Stone);
        self.set_block(9,15,5, BlockType::Stone);
        self.set_block(9,15,6, BlockType::Stone);
        self.set_block(9,15,7, BlockType::Stone);
        self.set_block(9,15,8, BlockType::Stone);
        self.set_block(9,15,9, BlockType::Stone);

        //y=14
        self.set_block(5,14,1, BlockType::Stone);
        self.set_block(5,14,2, BlockType::Stone);
        self.set_block(5,14,3, BlockType::Stone);
        self.set_block(5,14,4, BlockType::Stone);

        self.set_block(6,14,4, BlockType::Stone);
        self.set_block(7,14,4, BlockType::Stone);
        self.set_block(8,14,4, BlockType::Stone);

        self.set_block(0,14,0, BlockType::Stone);
        self.set_block(1,14,0, BlockType::Stone);
        self.set_block(2,14,0, BlockType::Stone);
        self.set_block(3,14,0, BlockType::Stone);
        self.set_block(4,14,0, BlockType::Stone);
        self.set_block(5,14,0, BlockType::Stone);
        self.set_block(6,14,0, BlockType::Stone);
        self.set_block(7,14,0, BlockType::Stone);
        self.set_block(8,14,0, BlockType::Stone);
        self.set_block(9,14,0, BlockType::Stone);

        self.set_block(9,14,1, BlockType::Stone);
        self.set_block(9,14,2, BlockType::Stone);
        self.set_block(9,14,3, BlockType::Stone);
        self.set_block(9,14,4, BlockType::Stone);
        self.set_block(9,14,5, BlockType::Stone);
        self.set_block(9,14,6, BlockType::Stone);
        self.set_block(9,14,7, BlockType::Stone);
        self.set_block(9,14,8, BlockType::Stone);
        self.set_block(9,14,9, BlockType::Stone);

        //y=13
        self.set_block(6,13,1, BlockType::Stone);
        self.set_block(6,13,2, BlockType::Stone);
        self.set_block(6,13,3, BlockType::Stone);

        self.set_block(7,13,3, BlockType::Stone);
        self.set_block(8,13,3, BlockType::Stone);

        self.set_block(0,13,0, BlockType::Stone);
        self.set_block(1,13,0, BlockType::Stone);
        self.set_block(2,13,0, BlockType::Stone);
        self.set_block(3,13,0, BlockType::Stone);
        self.set_block(4,13,0, BlockType::Stone);
        self.set_block(5,13,0, BlockType::Stone);
        self.set_block(6,13,0, BlockType::Stone);
        self.set_block(7,13,0, BlockType::Stone);
        self.set_block(8,13,0, BlockType::Stone);
        self.set_block(9,13,0, BlockType::Stone);

        self.set_block(9,13,1, BlockType::Stone);
        self.set_block(9,13,2, BlockType::Stone);
        self.set_block(9,13,3, BlockType::Stone);
        self.set_block(9,13,4, BlockType::Stone);
        self.set_block(9,13,5, BlockType::Stone);
        self.set_block(9,13,6, BlockType::Stone);
        self.set_block(9,13,7, BlockType::Stone);
        self.set_block(9,13,8, BlockType::Stone);
        self.set_block(9,13,9, BlockType::Stone);

        //y=12
        self.set_block(7,12,1, BlockType::Stone);
        self.set_block(7,12,2, BlockType::Stone);

        self.set_block(0,12,0, BlockType::Stone);
        self.set_block(1,12,0, BlockType::Stone);
        self.set_block(2,12,0, BlockType::Stone);
        self.set_block(3,12,0, BlockType::Stone);
        self.set_block(4,12,0, BlockType::Stone);
        self.set_block(5,12,0, BlockType::Stone);
        self.set_block(6,12,0, BlockType::Stone);
        self.set_block(7,12,0, BlockType::Stone);
        self.set_block(8,12,0, BlockType::Stone);
        self.set_block(9,12,0, BlockType::Stone);

        self.set_block(9,12,1, BlockType::Stone);
        self.set_block(9,12,2, BlockType::Stone);
        self.set_block(9,12,3, BlockType::Stone);
        self.set_block(9,12,4, BlockType::Stone);
        self.set_block(9,12,5, BlockType::Stone);
        self.set_block(9,12,6, BlockType::Stone);
        self.set_block(9,12,7, BlockType::Stone);
        self.set_block(9,12,8, BlockType::Stone);
        self.set_block(9,12,9, BlockType::Stone);

        

        self.set_block(8,12,2, BlockType::Stone);

        //y=11
        self.set_block(8,11,1, BlockType::Iron);

        self.set_block(0,11,0, BlockType::Stone);
        self.set_block(1,11,0, BlockType::Stone);
        self.set_block(2,11,0, BlockType::Stone);
        self.set_block(3,11,0, BlockType::Stone);
        self.set_block(4,11,0, BlockType::Stone);
        self.set_block(5,11,0, BlockType::Stone);
        self.set_block(6,11,0, BlockType::Stone);
        self.set_block(7,11,0, BlockType::Stone);
        self.set_block(8,11,0, BlockType::Stone);
        self.set_block(9,11,0, BlockType::Stone);

        self.set_block(9,11,1, BlockType::Stone);
        self.set_block(9,11,2, BlockType::Stone);
        self.set_block(9,11,3, BlockType::Stone);
        self.set_block(9,11,4, BlockType::Stone);
        self.set_block(9,11,5, BlockType::Stone);
        self.set_block(9,11,6, BlockType::Stone);
        self.set_block(9,11,7, BlockType::Stone);
        self.set_block(9,11,8, BlockType::Stone);
        self.set_block(9,11,9, BlockType::Stone);

        //y=10

        self.set_block(0,10,0, BlockType::Stone);
        self.set_block(1,10,0, BlockType::Stone);
        self.set_block(2,10,0, BlockType::Stone);
        self.set_block(3,10,0, BlockType::Stone);
        self.set_block(4,10,0, BlockType::Stone);
        self.set_block(5,10,0, BlockType::Stone);
        self.set_block(6,10,0, BlockType::Stone);
        self.set_block(7,10,0, BlockType::Stone);
        self.set_block(8,10,0, BlockType::Stone);
        self.set_block(9,10,0, BlockType::Stone);

        self.set_block(9,10,1, BlockType::Stone);
        self.set_block(9,10,2, BlockType::Stone);
        self.set_block(9,10,3, BlockType::Stone);
        self.set_block(9,10,4, BlockType::Stone);
        self.set_block(9,10,5, BlockType::Stone);
        self.set_block(9,10,6, BlockType::Stone);
        self.set_block(9,10,7, BlockType::Stone);
        self.set_block(9,10,8, BlockType::Stone);
        self.set_block(9,10,9, BlockType::Stone);

        self.set_block(0,10,1, BlockType::Iron);

        //y=9

        self.set_block(0,9,0, BlockType::Stone);
        self.set_block(1,9,0, BlockType::Stone);
        self.set_block(2,9,0, BlockType::Stone);
        self.set_block(3,9,0, BlockType::Stone);
        self.set_block(4,9,0, BlockType::Stone);
        self.set_block(5,9,0, BlockType::Stone);
        self.set_block(6,9,0, BlockType::Stone);
        self.set_block(7,9,0, BlockType::Stone);
        self.set_block(8,9,0, BlockType::Stone);
        self.set_block(9,9,0, BlockType::Stone);

        self.set_block(9,9,1, BlockType::Stone);
        self.set_block(9,9,2, BlockType::Stone);
        self.set_block(9,9,3, BlockType::Stone);
        self.set_block(9,9,4, BlockType::Stone);
        self.set_block(9,9,5, BlockType::Stone);
        self.set_block(9,9,6, BlockType::Stone);
        self.set_block(9,9,7, BlockType::Stone);
        self.set_block(9,9,8, BlockType::Stone);
        self.set_block(9,9,9, BlockType::Stone);

        self.set_block(0,9,1, BlockType::Iron);
        self.set_block(0,9,2, BlockType::Iron);

        self.set_block(1,9,1, BlockType::Iron);
        self.set_block(1,9,2, BlockType::Iron);

        //y=8

        self.set_block(0,8,0, BlockType::Stone);
        self.set_block(1,8,0, BlockType::Stone);
        self.set_block(2,8,0, BlockType::Stone);
        self.set_block(3,8,0, BlockType::Stone);
        self.set_block(4,8,0, BlockType::Stone);
        self.set_block(5,8,0, BlockType::Stone);
        self.set_block(6,8,0, BlockType::Stone);
        self.set_block(7,8,0, BlockType::Stone);
        self.set_block(8,8,0, BlockType::Stone);
        self.set_block(9,8,0, BlockType::Stone);

        self.set_block(9,8,1, BlockType::Stone);
        self.set_block(9,8,2, BlockType::Stone);
        self.set_block(9,8,3, BlockType::Stone);
        self.set_block(9,8,4, BlockType::Stone);
        self.set_block(9,8,5, BlockType::Stone);
        self.set_block(9,8,6, BlockType::Stone);
        self.set_block(9,8,7, BlockType::Stone);
        self.set_block(9,8,8, BlockType::Stone);
        self.set_block(9,8,9, BlockType::Stone);

        self.set_block(0,8,1, BlockType::Iron);
        self.set_block(0,8,2, BlockType::Iron);
        self.set_block(0,8,3, BlockType::Iron);

        self.set_block(1,8,1, BlockType::Iron);
        self.set_block(1,8,2, BlockType::Iron);
        self.set_block(1,8,3, BlockType::Iron);

        self.set_block(2,8,1, BlockType::Iron);
        self.set_block(2,8,2, BlockType::Iron);
        self.set_block(2,8,3, BlockType::Iron);

        

        //y=7
        self.set_block(0,7,0, BlockType::Stone);
        self.set_block(1,7,0, BlockType::Stone);
        self.set_block(2,7,0, BlockType::Stone);
        self.set_block(3,7,0, BlockType::Stone);
        self.set_block(4,7,0, BlockType::Stone);
        self.set_block(5,7,0, BlockType::Stone);
        self.set_block(6,7,0, BlockType::Stone);
        self.set_block(7,7,0, BlockType::Stone);
        self.set_block(8,7,0, BlockType::Stone);
        self.set_block(9,7,0, BlockType::Stone);

        self.set_block(0,7,1, BlockType::Stone);
        self.set_block(1,7,1, BlockType::Stone);
        self.set_block(2,7,1, BlockType::Stone);
        self.set_block(3,7,1, BlockType::Stone);
        self.set_block(4,7,1, BlockType::Stone);
        self.set_block(5,7,1, BlockType::Stone);
        self.set_block(6,7,1, BlockType::Stone);
        self.set_block(7,7,1, BlockType::Stone);
        self.set_block(8,7,1, BlockType::Stone);
        self.set_block(9,7,1, BlockType::Stone);

        self.set_block(0,7,2, BlockType::Stone);
        self.set_block(1,7,2, BlockType::Stone);
        self.set_block(2,7,2, BlockType::Stone);
        self.set_block(3,7,2, BlockType::Stone);
        self.set_block(4,7,2, BlockType::Stone);
        self.set_block(5,7,2, BlockType::Lava);
        self.set_block(6,7,2, BlockType::Stone);
        self.set_block(7,7,2, BlockType::Stone);
        self.set_block(8,7,2, BlockType::Stone);
        self.set_block(9,7,2, BlockType::Stone);

        self.set_block(0,7,3, BlockType::Stone);
        self.set_block(1,7,3, BlockType::Stone);
        self.set_block(2,7,3, BlockType::Stone);
        self.set_block(3,7,3, BlockType::Lava);
        self.set_block(4,7,3, BlockType::Lava);
        self.set_block(5,7,3, BlockType::Lava);
        self.set_block(6,7,3, BlockType::Stone);
        self.set_block(7,7,3, BlockType::Stone);
        self.set_block(8,7,3, BlockType::Stone);
        self.set_block(9,7,3, BlockType::Stone);

        self.set_block(0,7,4, BlockType::Stone);
        self.set_block(1,7,4, BlockType::Stone);
        self.set_block(2,7,4, BlockType::Stone);
        self.set_block(3,7,4, BlockType::Lava);
        self.set_block(4,7,4, BlockType::Lava);
        self.set_block(5,7,4, BlockType::Lava);
        self.set_block(6,7,4, BlockType::Lava);
        self.set_block(7,7,4, BlockType::Stone);
        self.set_block(8,7,4, BlockType::Stone);
        self.set_block(9,7,4, BlockType::Stone);

        self.set_block(0,7,5, BlockType::Stone);
        self.set_block(1,7,5, BlockType::Stone);
        self.set_block(2,7,5, BlockType::Stone);
        self.set_block(3,7,5, BlockType::Stone);
        self.set_block(4,7,5, BlockType::Lava);
        self.set_block(5,7,5, BlockType::Lava);
        self.set_block(6,7,5, BlockType::Stone);
        self.set_block(7,7,5, BlockType::Stone);
        self.set_block(8,7,5, BlockType::Stone);
        self.set_block(9,7,5, BlockType::Stone);

        self.set_block(0,7,6, BlockType::Stone);
        self.set_block(1,7,6, BlockType::Stone);
        self.set_block(2,7,6, BlockType::Stone);
        self.set_block(3,7,6, BlockType::Stone);
        self.set_block(4,7,6, BlockType::Stone);
        self.set_block(5,7,6, BlockType::Stone);
        self.set_block(6,7,6, BlockType::Stone);
        self.set_block(7,7,6, BlockType::Stone);
        self.set_block(8,7,6, BlockType::Stone);
        self.set_block(9,7,6, BlockType::Stone);

        self.set_block(0,7,7, BlockType::Stone);
        self.set_block(1,7,7, BlockType::Stone);
        self.set_block(2,7,7, BlockType::Stone);
        self.set_block(3,7,7, BlockType::Stone);
        self.set_block(4,7,7, BlockType::Stone);
        self.set_block(5,7,7, BlockType::Stone);
        self.set_block(6,7,7, BlockType::Stone);
        self.set_block(7,7,7, BlockType::Stone);
        self.set_block(8,7,7, BlockType::Iron);
        self.set_block(9,7,7, BlockType::Stone);

        self.set_block(0,7,8, BlockType::Iron);
        self.set_block(1,7,8, BlockType::Stone);
        self.set_block(2,7,8, BlockType::Stone);
        self.set_block(3,7,8, BlockType::Stone);
        self.set_block(4,7,8, BlockType::Stone);
        self.set_block(5,7,8, BlockType::Stone);
        self.set_block(6,7,8, BlockType::Stone);
        self.set_block(7,7,8, BlockType::Iron);
        self.set_block(8,7,8, BlockType::Stone);
        self.set_block(9,7,8, BlockType::Stone);

        self.set_block(0,7,9, BlockType::Iron);
        self.set_block(1,7,9, BlockType::Iron);
        self.set_block(2,7,9, BlockType::Stone);
        self.set_block(3,7,9, BlockType::Stone);
        self.set_block(4,7,9, BlockType::Stone);
        self.set_block(5,7,9, BlockType::Stone);
        self.set_block(6,7,9, BlockType::Stone);
        self.set_block(7,7,9, BlockType::Stone);
        self.set_block(8,7,9, BlockType::Stone);
        self.set_block(9,7,9, BlockType::Stone);







    }

    fn create_pyramid(&mut self, surface_level: usize) {
        // Create a stepped pyramid in the back-left corner, starting from surface level
        
        // Level 1 (base) - 3x3 on surface
        for x in 0..3 {
            for z in 0..3 {
                self.set_block(x, surface_level + 1, z, BlockType::Grass);
            }
        }

        // Level 2 - 2x2 (centered)
        for x in 0..2 {
            for z in 0..2 {
                self.set_block(x, surface_level + 2, z, BlockType::Grass);
            }
        }

        // Level 3 - 1x1 (top)
        self.set_block(0, surface_level + 3, 0, BlockType::Grass);

    
        self.set_block(1, surface_level + 1, 1, BlockType::Stone);
        self.set_block(2, surface_level + 1, 1, BlockType::Stone);
    }

    fn create_tree(&mut self, tree_x: usize, tree_z: usize, surface_level: usize) {
        // Create a tree starting from surface level
        
        // Tree trunk (5 blocks high starting from surface)
        for trunk_y in 0..5 {
            self.set_block(tree_x, surface_level + 1 + trunk_y, tree_z, BlockType::Wood);
        }
        
        // Leaves layer 1 (at trunk level 4) - 5x5 wide leaves around trunk
        for dx in -2..=2_i32 {
            for dz in -2..=2_i32 {
                let x = (tree_x as i32 + dx) as usize;
                let z = (tree_z as i32 + dz) as usize;
                if x < self.width && z < self.depth {
                    // Don't replace the trunk, and skip the corners for more natural shape
                    if !(dx == 0 && dz == 0) && !(dx.abs() == 2 && dz.abs() == 2) {
                        self.set_block(x, surface_level + 4, z, BlockType::Leaves);
                    }
                }
            }
        }
        
        // Leaves layer 2 (at trunk level 5) - 5x5 around trunk
        for dx in -2..=2_i32 {
            for dz in -2..=2_i32 {
                let x = (tree_x as i32 + dx) as usize;
                let z = (tree_z as i32 + dz) as usize;
                if x < self.width && z < self.depth {
                    // Don't replace the trunk, and skip the corners
                    if !(dx == 0 && dz == 0) && !(dx.abs() == 2 && dz.abs() == 2) {
                        self.set_block(x, surface_level + 5, z, BlockType::Leaves);
                    }
                }
            }
        }
        
        // Leaves layer 3 (above trunk level 6) - 3x3 including center
        for dx in -1..=1_i32 {
            for dz in -1..=1_i32 {
                let x = (tree_x as i32 + dx) as usize;
                let z = (tree_z as i32 + dz) as usize;
                if x < self.width && z < self.depth {
                    self.set_block(x, surface_level + 6, z, BlockType::Leaves);
                }
            }
        }

        // Single leaf "copito" on top - centered
        if surface_level + 7 < self.height {
            self.set_block(tree_x, surface_level + 7, tree_z, BlockType::Leaves);
        }
    }

    /// Convert world blocks to actual Cube objects for rendering
    pub fn generate_cubes(&self, block_manager: &crate::block::BlockManager) -> (Vec<crate::cube::Cube>, Vec<crate::cube::MultiFaceCube>) {
        let mut regular_cubes = Vec::new();
        let mut multi_face_cubes = Vec::new();
        
        for x in 0..self.width {
            for y in 0..self.height {
                for z in 0..self.depth {
                    if let Some(block_type) = self.blocks[x][y][z] {
                        // Convert world coordinates to actual 3D positions
                        let world_x = x as f32;
                        let world_y = y as f32; 
                        let world_z = z as f32;
                        
                        match block_type {
                            crate::block::BlockType::Grass => {
                                // Create grass cube with grass texture on top, dirt on other faces
                                let dirt_material = block_manager.get_material(crate::block::BlockType::Dirt).clone();
                                let grass_texture = block_manager.get_material(crate::block::BlockType::Grass).clone();
                                
                                let grass_cube = crate::cube::MultiFaceCube::grass_cube(
                                    crate::vector3::Vector3::new(world_x, world_y, world_z),
                                    crate::vector3::Vector3::new(world_x + 1.0, world_y + 1.0, world_z + 1.0),
                                    dirt_material,
                                    grass_texture,
                                );
                                
                                multi_face_cubes.push(grass_cube);
                            },
                            _ => {
                                // Regular single-material cubes
                                let material = block_manager.get_material(block_type).clone();
                                
                                let cube = crate::cube::Cube::new(
                                    crate::vector3::Vector3::new(world_x, world_y, world_z),
                                    crate::vector3::Vector3::new(world_x + 1.0, world_y + 1.0, world_z + 1.0),
                                    material,
                                );
                                
                                regular_cubes.push(cube);
                            }
                        }
                    }
                }
            }
        }
        
        println!("Generated {} regular cubes and {} multi-face cubes from world data", 
                 regular_cubes.len(), multi_face_cubes.len());
        
        (regular_cubes, multi_face_cubes)
    }
}