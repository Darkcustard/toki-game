
use super::utility as util;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Vec2 {

    pub x : f32,
    pub y : f32,

}

impl Vec2 {

    pub fn new ( x : f32, y : f32) -> Vec2 {
        Vec2 { x:x, y:y }
    }

    pub fn to_array(&self) -> [f32;2] {
        [self.x, self.y]
    }

    pub fn copy (&self ) -> Vec2 {
        Vec2 { x: self.x, y : self.y }

    }

    pub fn plus (&self, additive : &Vec2 ) -> Vec2 {
        Vec2::new(self.x + additive.x, self.y + additive.y)
    }



}

impl PartialEq for Vec2 {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}




pub struct Edge {

    pub start : Vec2,
    pub end : Vec2,

}

impl Edge {

    pub fn new ( start : Vec2, end : Vec2 ) -> Edge {
        Edge { start : start, end : end }
    }

    pub fn copy( &self ) -> Edge {
        Edge { start : self.start.copy(), end : self.end.copy() }
    }



}



pub struct Vec3 {

    pub x : f32,
    pub y : f32,
    pub z : f32,

}

impl Vec3 {

    pub fn new ( x : f32, y : f32, z : f32) -> Vec3 {
        Vec3 { x:x, y:y, z:z }
    }

    pub fn to_array(&self) -> [f32;3] {
        [self.x, self.y, self.z]
    }

}


pub struct Clock {

    pub tick : u64,
    time_at_last_tick : u128,

}

impl Clock{

    pub fn new () -> Clock {

        Clock { tick : 0, time_at_last_tick : SystemTime::now().duration_since(UNIX_EPOCH).expect("Error Processing Time").as_millis()}
    
    } 

    pub fn update ( &mut self ) -> f64 {
        
        let current = SystemTime::now().duration_since(UNIX_EPOCH).expect("Error Processing Time").as_millis();
        let dt = ( current - self.time_at_last_tick ) as f64 / 1000.0;
        self.tick += 1;
        self.time_at_last_tick = current;

        dt
        
    }


}



pub struct TextureRenderData {

    pub texture_id : u32,
    pub data : [f32; 30],

}

impl TextureRenderData {

    pub fn new ( texture_id : u32, data : [f32; 30] ) -> TextureRenderData {
        TextureRenderData { texture_id: texture_id, data:data }
    }


}


pub struct TextureRenderer {

    pub targets : Vec<TextureRenderData>, 
    pub render_data : Vec<(u32, Vec<f32>)>,

}

impl TextureRenderer {

    pub fn new () -> TextureRenderer {
        TextureRenderer { targets : Vec::new(), render_data : Vec::new() }
    }


    pub fn calculate_render_data( &mut self ) {
        
        let mut data : Vec<(u32, Vec<f32>)> = Vec::new();

        for target in &self.targets{

            // Check a matching texture group exists
            let mut sorted = false;
            let id = target.texture_id;


            let data_length = data.len();

            // Iterate over groups and append if texture group found
            for group_index in 0..data_length {

                let group_id = data[group_index].0; 
                let group_data = &mut data[group_index].1;



                if (group_id == id) {
                    group_data.extend(target.data);
                    sorted = true;
                }

            }


            // if Texture group not found, create a new one...
            if !sorted {

                let mut group_data : Vec<f32> = Vec::new();
                group_data.extend(target.data);
                let group_id = target.texture_id;

                data.push((group_id, group_data));

            }



        }

        self.render_data = data;

    }

    pub fn clear(&mut self) {
        self.targets = Vec::new();
        self.render_data = Vec::new();
    }

}




pub struct Player {

    pub pos : Vec2,
    size : Vec2,
    depth : f32,

    pub texture_id : u32,

}

impl Player {

    pub fn new ( pos : Vec2, size : Vec2 ) -> Player {
        Player { pos : pos, size : size, depth : 0.0, texture_id : 2 }
    }

    pub fn get_drawdata( &self ) -> TextureRenderData {

        let bl = [self.pos.x - self.size.x / 2.0, self.pos.y - self.size.y / 2.0];
        let tl = [self.pos.x - self.size.x / 2.0, self.pos.y + self.size.y / 2.0];
        let br = [self.pos.x + self.size.x / 2.0, self.pos.y - self.size.y / 2.0];
        let tr = [self.pos.x + self.size.x / 2.0, self.pos.y + self.size.y / 2.0];



        let raw = [

            bl[0], bl[1], self.depth, 0.0, 0.0,
            tl[0], tl[1], self.depth, 0.0, 1.0,
            br[0], br[1], self.depth, 1.0, 0.0,
            br[0], br[1], self.depth, 1.0, 0.0,
            tl[0], tl[1], self.depth, 0.0, 1.0,
            tr[0], tr[1], self.depth, 1.0, 1.0,
            
            
            ];


                
        let data = TextureRenderData::new(self.texture_id, raw);
        
        data



    }


    pub fn handle_keyboard_inputs ( &mut self, event_pump : &super::render::sdl2::EventPump , dt : f32 ) {

        for code in event_pump.keyboard_state().pressed_scancodes(){

            let key = code.name().to_lowercase() as String;

            match key.as_str() {

                "w" => {self.pos.y += dt*0.5},
                "s" => {self.pos.y -= dt*0.5},
                "a" => {self.pos.x -= dt*0.5},
                "d" => {self.pos.x += dt*0.5},
                
                _ => {},
              }

          }     


    }


}




pub struct DefaultTile {

    pub texture_id : u32,

    pub pos : Vec2,
    pub size : Vec2,

    depth : f32,
    pub solid : bool,

    pub active_edges : [bool;4],
    pub edge_ids : [u32;4],
    pub vertices : [Vec2;4],
    pub edges : [Edge;4],


}

impl DefaultTile {

    pub fn new ( uTextureID : u32, pos : Vec2, size : Vec2, fDepth : f32, solid : bool ) -> DefaultTile {

        let edge_ids : [u32;4] = [0,0,0,0];

        let tl = pos.copy();
        let tr = pos.plus(&Vec2::new(size.x, 0.0));
        let br = pos.plus(&size);
        let bl = pos.plus(&Vec2::new(0.0, size.y));

        let vertices : [Vec2;4] = [tl.copy(), tr.copy(), br.copy(), bl.copy()];
        
        let top = Edge::new(tl.copy(), tr.copy());
        let right = Edge::new(br.copy(), tr.copy());
        let bottom = Edge::new(bl.copy(), br.copy());
        let left = Edge::new(bl.copy(), tl.copy());

        let edges : [Edge;4] = [top, right, bottom, left];


        DefaultTile { texture_id : uTextureID, pos : pos, size : size, depth : fDepth, solid : solid, edge_ids : edge_ids, vertices : vertices, edges : edges, active_edges : [false, false, false, false] }
    }

    pub fn get_drawdata( &self ) -> TextureRenderData {

        let bl = [self.pos.x - self.size.x / 2.0, self.pos.y - self.size.y / 2.0];
        let tl = [self.pos.x - self.size.x / 2.0, self.pos.y + self.size.y / 2.0];
        let br = [self.pos.x + self.size.x / 2.0, self.pos.y - self.size.y / 2.0];
        let tr = [self.pos.x + self.size.x / 2.0, self.pos.y + self.size.y / 2.0];



        let raw = [

            bl[0], bl[1], self.depth, 0.0, 0.0,
            tl[0], tl[1], self.depth, 0.0, 1.0,
            br[0], br[1], self.depth, 1.0, 0.0,
            br[0], br[1], self.depth, 1.0, 0.0,
            tl[0], tl[1], self.depth, 0.0, 1.0,
            tr[0], tr[1], self.depth, 1.0, 1.0,
            
            
            ];


                
        let data = TextureRenderData::new(self.texture_id, raw);
        
        data



    }

}




pub struct Light {

    pub color : Vec3,
    pub pos : Vec2,
    pub radius : f32,
    pub brightness : f32,

}

impl Light {

    pub fn new( color : Vec3, pos : Vec2, radius : f32, brightness : f32 ) -> Light {
        Light { color : color, pos : pos, radius : radius, brightness : brightness }
    }


}
