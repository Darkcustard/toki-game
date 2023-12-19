
use crate::object::Vec2;

use super::perlin_2d as perlin;
use super::object;
use rand;


pub struct Level {

    key_found : bool,

    exit_tile_location : [u32;2],
    size : [u32;2],
    pub tiles : Vec<object::DefaultTile>,


}



impl Level {

    pub fn new ( size : [u32;2], tile_size : [f32;2] ) -> Level {
        
        let mut tiles : Vec<object::DefaultTile> = Vec::new();

        // Tile Texturemap
        let mut octaves : Vec<[u64;2]> = Vec::new();
        octaves.push([10,10]);
        octaves.push([20,20]);
        let texture_map = perlin::NoiseMap2D::new(octaves);

        for i in 0..size[0]*size[1] {

            let col = i % size[0];
            let row = (i / size[1]);
            let texture_value = texture_map.poll(col as f64 / size[0] as f64,row as f64 / size[1] as f64);
            let mut texture_id = 0;
            
            if texture_value <= 0.5 {
                texture_id = 1
            }

            tiles.push(object::DefaultTile::new(
                texture_id,
                Vec2::new(col as f32*tile_size[0], row as f32*tile_size[1]),
                Vec2::new(tile_size[0], tile_size[1]),
                0.0,
                false,

            ))


        }


        Level { key_found : false, exit_tile_location : [0, size[1]-1], size : size, tiles : tiles }

    }





}