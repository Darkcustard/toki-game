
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
    pub vertex_data : [f32; 18],
    pub texture_data : [f32; 12],

}

impl TextureRenderData {

    pub fn new ( texture_id : u32, vertex_data : [f32; 18], texture_data : [f32;12] ) -> TextureRenderData {
        TextureRenderData { texture_id: texture_id, vertex_data: vertex_data, texture_data : texture_data }
    }


}


pub struct TextureRenderer {

    pub targets : Vec<TextureRenderData>, 

}

impl TextureRenderer {

    pub fn new () -> TextureRenderer {
        TextureRenderer { targets : Vec::new() }
    }

    fn splice_vertex_texture_data( &self, vertex_data : [f32;18], texture_data : [f32;12]) -> Vec<f32>{

        let mut spliced_data : Vec<f32> = Vec::new();


        for x in 0..texture_data.len()/2{

            let vertex_index = x*3;
            let texture_index = x*2;

            // Vertex_data
            spliced_data.push(vertex_data[vertex_index]);
            spliced_data.push(vertex_data[vertex_index+1]);
            spliced_data.push(vertex_data[vertex_index+2]);

            // Texture_data
            spliced_data.push(texture_data[texture_index]);
            spliced_data.push(texture_data[texture_index+1]);
        }



        spliced_data
    }

    pub fn get_render_data( &self ) -> Vec<(u32, Vec<f32>)> {
        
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
                    group_data.extend(self.splice_vertex_texture_data(target.vertex_data,target.texture_data));
                    sorted = true;
                }

            }


            // if Texture group not found, create a new one...
            if !sorted {

                let mut group_data : Vec<f32> = Vec::new();
                group_data.extend(self.splice_vertex_texture_data(target.vertex_data,target.texture_data));
                let group_id = target.texture_id;

                data.push((group_id, group_data));

            }



        }

        data

    }

    pub fn clear(&mut self) {
        self.targets = Vec::new();
    }

}




pub struct Player {

    pub pos : Vec2,
    size : Vec2,
    depth : f32,

    texture_id : u32,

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

        let vertex_data: [f32;18] = [

                // Triangle 1
                bl[0], bl[1], self.depth,
                tl[0], tl[1], self.depth,
                br[0], br[1], self.depth,

                // Triangle 2
                br[0], br[1], self.depth,
                tl[0], tl[1], self.depth,
                tr[0], tr[1], self.depth,

        ];

        let texture_data: [f32;12] = [

                0.0, 0.0,
                0.0, 1.0,
                1.0, 0.0,

                1.0, 0.0,
                0.0, 1.0,
                1.0, 1.0,

        ];

        let data = TextureRenderData::new(self.texture_id, vertex_data, texture_data);
        
        data



    }


    pub fn handle_keyboard_inputs ( &mut self, event_pump : &super::render::sdl2::EventPump , dt : f32 ) {

        for code in event_pump.keyboard_state().pressed_scancodes(){

            let key = code.name().to_lowercase() as String;

            match key.as_str() {

                "w" => {self.pos.y += dt},
                "s" => {self.pos.y -= dt},
                "a" => {self.pos.x -= dt},
                "d" => {self.pos.x += dt},
                
                _ => {},
              }

          }     


    }


}




pub struct DefaultTile {

    texture_id : u32,
    
    pub pos : Vec2,
    pub size : Vec2,
    depth : f32,

}

impl DefaultTile {

    pub fn new ( uTextureID : u32, pos : Vec2, size : Vec2, fDepth : f32 ) -> DefaultTile {
        DefaultTile { texture_id : uTextureID, pos : pos, size : size, depth : fDepth }
    }


    pub fn get_drawdata( &self ) -> TextureRenderData {

        let bl = [self.pos.x - self.size.x / 2.0, self.pos.y - self.size.y / 2.0];
        let tl = [self.pos.x - self.size.x / 2.0, self.pos.y + self.size.y / 2.0];
        let br = [self.pos.x + self.size.x / 2.0, self.pos.y - self.size.y / 2.0];
        let tr = [self.pos.x + self.size.x / 2.0, self.pos.y + self.size.y / 2.0];

        let vertex_data: [f32;18] = [

                // Triangle 1
                bl[0], bl[1], self.depth,
                tl[0], tl[1], self.depth,
                br[0], br[1], self.depth,

                // Triangle 2
                br[0], br[1], self.depth,
                tl[0], tl[1], self.depth,
                tr[0], tr[1], self.depth,

        ];

        let texture_data: [f32;12] = [

                0.0, 0.0,
                0.0, 1.0,
                1.0, 0.0,

                1.0, 0.0,
                0.0, 1.0,
                1.0, 1.0,

        ];

        let data = TextureRenderData::new(self.texture_id, vertex_data, texture_data);
        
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
