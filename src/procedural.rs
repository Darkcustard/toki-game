
use crate::object::Vec2;

use super::perlin_2d as perlin;
use super::object;
use rand;
use rand::Rng;
use super::utility;


pub struct Level {

    key_found : bool,

    exit_tile_location : [u32;2],
    pub size : [u32;2],
    pub tiles : Vec<object::DefaultTile>,
    pub walls : Vec<f32>,

    pub wall_edge_pool : Vec<object::Edge>,
    pub wall_vertex_pool : Vec<object::Vec2>,


}



impl Level {

    pub fn new ( size : [u32;2], tile_size : [f32;2] ) -> Level {
        
        let mut rng = rand::thread_rng();
        let mut tiles : Vec<object::DefaultTile> = Vec::new();
        let mut walls : Vec<f32> = vec![0.0;(size[0]*size[1]) as usize];
        let mut wall_ruin_coeff = 0.75;

        // Border Walls

        for i in 0..size[0]*size[1] {

            let col = i % size[0];
            let row = (i / size[0]);

            // Border Walls
            if col == 0 || col == size[0] - 1 {
                walls[i as usize] = 1.0;
            }
            else if row == 0 || row == size[1] - 1 {
                walls[i as usize] = 1.0;
            }

        }


        // Ruins
        for i in 0..rng.gen_range(5..9) {

            let left = rng.gen_range(0..(size[0]-12));
            let bottom = rng.gen_range(0..(size[1]-12));
            let width = rng.gen_range(3..12);
            let height = rng.gen_range(3..12);

            // Horizontal
            for i in 0..width+1 {

                // Top
                if rng.gen_bool(wall_ruin_coeff) { walls[(bottom*size[1] + size[1]*height+ left + i) as usize] = 1.0; }

                // Bottom
                if rng.gen_bool(wall_ruin_coeff) {walls[(bottom*size[1] + left + i) as usize] = 1.0;}

            }

            // Vertical
            for i in 0..height+1 {

                // Top
                if rng.gen_bool(wall_ruin_coeff) { walls[(bottom*size[1] + width + left + i*size[1]) as usize] = 1.0; }

                // Bottom
                if rng.gen_bool(wall_ruin_coeff) { walls[(bottom*size[1] + left + i*size[1]) as usize] = 1.0; }

            }




        }

        // Tile Texturemap
        let mut octaves : Vec<[u64;2]> = Vec::new();
        octaves.push([10,10]);
        octaves.push([20,20]);
        let texture_map = perlin::NoiseMap2D::new(octaves);

        for i in 0..size[0]*size[1] {

            let col = i % size[0];
            let row = (i / size[0]);
            let texture_value = texture_map.poll(col as f64 / size[0] as f64,row as f64 / size[1] as f64);
            let mut texture_id = 0;
            let mut solid = false;
            let mut depth = 1.0;
            
            // Different Path Textures
            if texture_value <= 0.5 {
                texture_id = 1
            }

            // Assign Wall Textures
            if walls[i as usize] == 1.0 {
                solid = true;
                depth = 0.0;
                texture_id = 3;

                // If wall not below Become Below wall
                if row == 0{
                    texture_id = 4;
                }
                else if !(walls[(i-size[0]) as usize] == 1.0){
                    texture_id = 4;
                }

            }

            tiles.push(object::DefaultTile::new(
                texture_id,
                Vec2::new(col as f32*tile_size[0], row as f32*tile_size[1]),
                Vec2::new(tile_size[0], tile_size[1]),
                depth,
                solid,

            ))


        }


        Level { key_found : false, exit_tile_location : [0, size[1]-1], size : size, tiles : tiles, walls:walls, wall_edge_pool : Vec::new(), wall_vertex_pool : Vec::new() }

    }

    pub fn tiles_find_active_edges(&mut self) {

        for i in 0..self.tiles.len() {

            if self.tiles[i].solid {

                // Check Up
                if (self.size[0])*(self.size[1]-1) > i as u32{

                    if !self.tiles[i+self.size[0] as usize].solid{
                        self.tiles[i].active_edges[0] = true
                    }

                }

                // Check Down
                if i as u32 > self.size[0]-1 {

                    if !self.tiles[i-self.size[0] as usize].solid{
                        self.tiles[i].active_edges[2] = true
                    }

                }

                // Check Right
                if i as u32 % self.size[0] < self.size[0]-1{

                    if !self.tiles[i+1].solid{
                        self.tiles[i].active_edges[1] = true
                    }

                }

                // Check Left
                if i as u32 % self.size[0] > 0{

                    if !self.tiles[i-1].solid{
                        self.tiles[i].active_edges[3] = true
                    }
                }

            }


        }

    }

    pub fn form_polygon_edges_from_grid(&mut self) {

        self.wall_edge_pool = Vec::new();
        
        let mut edge_id: u32 = 0;

        for i in 0..self.tiles.len(){

            if self.tiles[i].solid{

                // Top Edge
                if self.tiles[i].active_edges[0] {
                    
                    if i % self.size[0] as usize > 0{

                        if self.tiles[i-1].active_edges[0] {
                            
                            // Extend Edge
                            self.wall_edge_pool[self.tiles[i-1].edge_ids[0] as usize].end = self.tiles[i].edges[0].end.copy();
                            self.tiles[i].edge_ids[0] = self.tiles[i-1].edge_ids[0];

                        }

                        else{

                            // Create New Edge for edge pool
                            self.wall_edge_pool.push(self.tiles[i].edges[0].copy());
                            self.tiles[i].edge_ids[0] = edge_id;
                            edge_id += 1;

                        }

                    }
                    else{

                        // Create New Edge for edge pool
                        self.wall_edge_pool.push(self.tiles[i].edges[0].copy());
                        self.tiles[i].edge_ids[0] = edge_id;
                        edge_id += 1;

                    }
                }

                // Bottom Edge
                if self.tiles[i].active_edges[2] {

                    if i % self.size[0] as usize > 0{

                        if self.tiles[i-1].active_edges[2] {
                            
                            // Extend Edge
                            self.wall_edge_pool[self.tiles[i-1].edge_ids[2] as usize].end = self.tiles[i].edges[2].end.copy();
                            self.tiles[i].edge_ids[2] = self.tiles[i-1].edge_ids[2];

                        }

                        else{

                            // Create New Edge for edge pool
                            self.wall_edge_pool.push(self.tiles[i].edges[2].copy());
                            self.tiles[i].edge_ids[2] = edge_id;
                            edge_id += 1;

                        }

                    }
                    else{

                        // Create New Edge for edge pool
                        self.wall_edge_pool.push(self.tiles[i].edges[2].copy());
                        self.tiles[i].edge_ids[2] = edge_id;
                        edge_id += 1;

                    }

                }

                // Left Edge
                if self.tiles[i].active_edges[3] {

                    if self.size[0] < i as u32{

                        if self.tiles[i-self.size[0] as usize].active_edges[3] {
                            
                            // Extend Edge
                            self.wall_edge_pool[self.tiles[i-self.size[0] as usize].edge_ids[3] as usize].end = self.tiles[i].edges[3].end.copy();
                            self.tiles[i].edge_ids[3] = self.tiles[i-self.size[0] as usize].edge_ids[3];

                        }

                        else{

                            // Create New Edge for edge pool
                            self.wall_edge_pool.push(self.tiles[i].edges[3].copy());
                            self.tiles[i].edge_ids[3] = edge_id;
                            edge_id += 1;

                        }

                    }
                    else{

                        // Create New Edge for edge pool
                        self.wall_edge_pool.push(self.tiles[i].edges[3].copy());
                        self.tiles[i].edge_ids[3] = edge_id;
                        edge_id += 1;

                    }
                }



                // Right Edge

                
                if self.tiles[i].active_edges[1] {

                    if self.size[0] < i as u32{

                        if self.tiles[i-self.size[0] as usize].active_edges[1] {
                            
                            // Extend Edge
                            self.wall_edge_pool[self.tiles[i-self.size[0] as usize].edge_ids[1] as usize].end = self.tiles[i].edges[1].end.copy();
                            self.tiles[i].edge_ids[1] = self.tiles[i-self.size[0] as usize].edge_ids[1];

                        }

                        else{

                            // Create New Edge for edge pool
                            self.wall_edge_pool.push(self.tiles[i].edges[1].copy());
                            self.tiles[i].edge_ids[1] = edge_id;
                            edge_id += 1;

                        }

                    }
                    else{

                        // Create New Edge for edge pool
                        self.wall_edge_pool.push(self.tiles[i].edges[1].copy());
                        self.tiles[i].edge_ids[1] = edge_id;
                        edge_id += 1;

                    }
                }


            }
        }
    }

    pub fn calculate_polygon_vertices(&mut self) {

        self.wall_vertex_pool = Vec::new();
        
        for edge in &self.wall_edge_pool{

            if !self.wall_vertex_pool.contains(&edge.start) { self.wall_vertex_pool.push( edge.start.copy()) }
            if !self.wall_vertex_pool.contains(&edge.end) { self.wall_vertex_pool.push( edge.end.copy()) }

        }
        



    }

}