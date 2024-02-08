
use super::utility as util;
use std::time::{SystemTime, UNIX_EPOCH};
use super::procedural::{Level};

pub trait CollidingBody {
    fn handle_terrain_collisions( &mut self,  level : &Level );
}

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

    pub fn minus (&self, subtractor : &Vec2 ) -> Vec2 {
        Vec2::new(self.x - subtractor.x, self.y - subtractor.y)
    }

    pub fn mult (&self, multiplier : f32) -> Vec2 {
        Vec2::new(self.x*multiplier, self.y*multiplier)
    }

    pub fn distance_to(&self, target : &Vec2 ) -> f32 {
        ((self.x-target.x).powi(2)+(self.y-target.y).powi(2)).sqrt()
    }

    pub fn from_array( array : &[f32;2]) -> Vec2 {
        Vec2::new(array[0], array[1])
    }

    pub fn get_magnitude(&self) -> f32{
        (self.x.powi(2)+self.y.powi(2)).powf(0.5)
    }

    pub fn dot(&self, vector : Vec2) -> f32{
        self.x*vector.x + self.y*vector.y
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

    pub fn get_midpoint(&self) -> Vec2{
        Vec2::new((self.start.x+self.end.x)/2.0,(self.start.y+self.start.y)/2.0)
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

    pub fn copy(&self) -> Vec3{
        Vec3 {x:self.x, y:self.y, z:self.z}
    }

    pub fn to_array(&self) -> [f32;3] {
        [self.x, self.y, self.z]
    }

    pub fn mult_f32 (&self, multiplier : f32) -> Vec3 {
        Vec3::new(self.x*multiplier, self.y*multiplier, self.z*multiplier)
    }

    pub fn get_magnitude(&self) -> f32{
        (self.x.powi(2) + self.y.powi(2) + self.z.powi(2)).powf(0.5)
    }

    pub fn set_magnitude(&mut self, magnitude : f32) {

        let current_magnitude = self.get_magnitude();

        if current_magnitude == 0.0{
            println!("WARN: setting magnitude of 0,0,0 Vec3...")
        }
        else{
            self.x /= current_magnitude;
            self.y /= current_magnitude;
            self.z /= current_magnitude;

            self.x *= magnitude;
            self.y *= magnitude;
            self.z *= magnitude;

        }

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
    pub vel : Vec2,

    pub size : Vec2,
    pub edges : [Edge;4], 
    pub speed : f32,

    depth : f32,

    pub texture_id : u32,

}

impl Player {

    pub fn new ( pos : Vec2, size : Vec2 ) -> Player {

        let edges = [

        Edge::new(pos.copy(), pos.plus(&Vec2::new(size.x, 0.0))),
        Edge::new(pos.plus(&Vec2::new(size.x, -size.y)), pos.plus(&Vec2::new(size.x, 0.0))),
        Edge::new(pos.plus(&Vec2::new(0.0, -size.y)), pos.plus(&Vec2::new(size.x, -size.y))),
        Edge::new(pos.plus(&Vec2::new(0.0, -size.y)), pos.copy()),

    ];

        Player { pos : pos, size : size, depth : 0.0, texture_id : 2, vel : Vec2::new(0.0,0.0),edges:edges, speed:0.5 }
    }

    pub fn get_perspective( &self ) -> [f32;2]{
        self.pos.plus(&Vec2::new(self.size.x, -self.size.y).mult(0.5)).to_array()
    }

    pub fn get_drawdata( &self ) -> TextureRenderData {

        let bl = [self.pos.x, self.pos.y - self.size.y];
        let tl = [self.pos.x, self.pos.y];
        let br = [self.pos.x + self.size.x, self.pos.y - self.size.y];
        let tr = [self.pos.x + self.size.x, self.pos.y];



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


    pub fn handle_keyboard_inputs ( &mut self, event_pump : &super::render::sdl2::EventPump ) {


        let mut direction = Vec2::new(0.0,0.0);

        for code in event_pump.keyboard_state().pressed_scancodes(){

            let key = code.name().to_lowercase() as String;

            match key.as_str() {

                "w" => {direction.y += 1.0},
                "s" => {direction.y -= 1.0},
                "a" => {direction.x -= 1.0},
                "d" => {direction.x += 1.0},
                
                _ => {},
              }

          }    

          if direction.get_magnitude() > 0.0{
            let angle = direction.y.atan2(direction.x);
            self.vel = Vec2::new(angle.cos()*self.speed, angle.sin()*self.speed);
          }
          else{
            self.vel = Vec2::new(0.0, 0.0);
          }

    }

    fn update_hitbox(&mut self){

        self.edges = [

            Edge::new(self.pos.copy(), self.pos.plus(&Vec2::new(self.size.x, 0.0))),
            Edge::new(self.pos.plus(&Vec2::new(self.size.x, -self.size.y)), self.pos.plus(&Vec2::new(self.size.x, 0.0))),
            Edge::new(self.pos.plus(&Vec2::new(0.0, -self.size.y)), self.pos.plus(&Vec2::new(self.size.x, -self.size.y))),
            Edge::new(self.pos.plus(&Vec2::new(0.0, -self.size.y)), self.pos.copy()),

        ]


    }

    pub fn update(&mut self, dt : f32){

        self.pos = self.pos.plus(&self.vel.mult(dt));


        self.update_hitbox();

    }


}

impl CollidingBody for Player{

    fn handle_terrain_collisions( &mut self, level : &Level ) {

        let up = Vec2::new(0.0, 1.0);
        let down = Vec2::new(0.0, -1.0);
        let right = Vec2::new(1.0, 0.0);
        let left = Vec2::new(-1.0, 0.0);

        let up_midpoint = self.edges[0].get_midpoint();
        let right_midpoint = self.edges[1].get_midpoint();
        let down_midpoint = self.edges[2].get_midpoint();
        let left_midpoint = self.edges[3].get_midpoint();

        let mut collision_resolve_distances : Vec<f32> = Vec::new();
        let mut collision_resolve_positions : Vec<Vec2> = Vec::new();


        for i in 0..level.wall_edge_pool.len(){

            let edge = &level.wall_edge_pool[i];
            let normal = &level.wall_edge_normals[i];
            let edge_midpoint = edge.get_midpoint();
            let up_to_edge = edge_midpoint.minus(&up_midpoint);


            match normal{

                up => {

                    // Vertical domain check
                    if up_midpoint.y - edge_midpoint.y < self.size.y && up_midpoint.y > edge_midpoint.y{

                        // Horizontal domain check
                        if self.pos.x > edge.start.x - self.size.x && self.pos.x < edge.end.x{

                            // Dot product check
                            if normal.dot(up_to_edge) > 0.0{

                                // Collision occurred
                                collision_resolve_distances.push(up_midpoint.y - edge_midpoint.y);
                                collision_resolve_positions.push(Vec2::new(self.pos.x, edge_midpoint.y));

                            }

                        }                        

                    }

                }



                _ => {}

            }
        }

        // Check if any collisions need resolving
        if collision_resolve_distances.len() > 0{

            let best_tweak_index = collision_resolve_distances.iter().position(|&r| r==util::min_value_vecf32(&collision_resolve_distances)).unwrap();
            let best_tweak = collision_resolve_positions[best_tweak_index].copy();
            self.pos = best_tweak;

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
    pub edge_normals : [Vec2;4],
    pub edges : [Edge;4],


}

impl DefaultTile {

    pub fn new ( uTextureID : u32, pos : Vec2, size : Vec2, fDepth : f32, solid : bool ) -> DefaultTile {

        let edge_ids : [u32;4] = [0,0,0,0];

        let bl = Vec2::new(pos.x, pos.y - size.y);
        let tl = Vec2::new(pos.x, pos.y);
        let br = Vec2::new(pos.x + size.x, pos.y - size.y);
        let tr = Vec2::new(pos.x + size.x, pos.y);

        let vertices : [Vec2;4] = [tl.copy(), tr.copy(), br.copy(), bl.copy()];
        
        let top = Edge::new(tl.copy(), tr.copy());
        let right = Edge::new(br.copy(), tr.copy());
        let bottom = Edge::new(bl.copy(), br.copy());
        let left = Edge::new(bl.copy(), tl.copy());

        let edges : [Edge;4] = [top, right, bottom, left];
        let normals : [Vec2;4] = [

            Vec2::new(0.0,1.0),
            Vec2::new(1.0,0.0),
            Vec2::new(0.0,-1.0),
            Vec2::new(-1.0,0.0),
        
        ];


        DefaultTile { texture_id : uTextureID, pos : pos, size : size, depth : fDepth, solid : solid, edge_ids : edge_ids, vertices : vertices, edges : edges, active_edges : [false, false, false, false], edge_normals : normals }
    }

    pub fn get_drawdata( &self ) -> TextureRenderData {

        let bl = [self.pos.x, self.pos.y - self.size.y];
        let tl = [self.pos.x, self.pos.y];
        let br = [self.pos.x + self.size.x, self.pos.y - self.size.y];
        let tr = [self.pos.x + self.size.x, self.pos.y];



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
    pub strength : f32,
    pub penetration : f32,
    pub light_value : Vec3,


}

impl Light {

    pub fn new( pos : Vec2, color : Vec3, strength : f32, penetration : f32 ) -> Light {

        let mut light_value = color.copy();
        light_value.set_magnitude(strength);
        Light { color : color, pos : pos, strength : strength, light_value : light_value, penetration : penetration }
    }


}
