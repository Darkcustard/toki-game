
use sdl2::mouse;

use crate::procedural;
use crate::traits::CollidingBody;

use super::utility as util;
use std::collections::btree_map::Range;
use std::time::{SystemTime, UNIX_EPOCH};
use super::procedural::{Level};
use super::enums;
use super::traits;
use super::render::sdl2;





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

    pub fn get_normalized(&self) -> Vec2{

        let magnitude = self.get_magnitude();

        if magnitude > 0.0{
            self.div(magnitude)
        }
        else{
            Vec2::new(0.0,0.0)
        }
    }

    pub fn plus (&self, additive : &Vec2 ) -> Vec2 {
        Vec2::new(self.x + additive.x, self.y + additive.y)
    }

    pub fn minus (&self, subtractor : &Vec2 ) -> Vec2 {
        Vec2::new(self.x - subtractor.x, self.y - subtractor.y)
    }

    pub fn div_vec2(&self, multiplier : &Vec2 ) -> Vec2{
        Vec2::new(self.x/multiplier.x, self.y/multiplier.y)
    }

    pub fn mult (&self, multiplier : f32) -> Vec2 {
        Vec2::new(self.x*multiplier, self.y*multiplier)
    }

    pub fn div (&self, divisor : f32) -> Vec2 {
        Vec2::new(self.x/divisor, self.y/divisor)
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



pub struct Projectile{

    pub pos : Vec2,
    pub direction : Vec2,
    pub alive : bool,
    pub radius : f32,
    pub speed : f32,
    pub color : Vec3,
    pub modifiers : Vec<enums::ProjectileModifier>,

    pub damage : f32,
    pub team : enums::Affiliation,
    pub light : enums::ProjectileLight,


}


impl Projectile {

    pub fn new( pos : Vec2, direction : Vec2, damage : f32, speed : f32, radius : f32, color : Vec3, light : enums::ProjectileLight, team : enums::Affiliation, modifiers : Vec<enums::ProjectileModifier> ) -> Projectile{

        Projectile{

            pos : pos,
            direction : direction,
            damage : damage,
            speed : speed,
            radius : radius,
            color : color,
            light : light,
            team : team,
            alive : true,
            modifiers : modifiers,

        }
    }

    pub fn wall_bounce(&mut self, level : &procedural::Level, wall_id : usize) {

        let wall = &level.wall_edge_pool[wall_id as usize];
        let normal = &level.wall_edge_normals[wall_id as usize];
        let wall_midpoint = wall.get_midpoint();
        
        
        if normal.x == 0.0{
            self.pos = Vec2::new(self.pos.x, wall_midpoint.y + normal.y*self.radius);

            if normal.y.signum() != self.direction.y.signum(){
                self.direction.y *= -1.0;
            }
        }
        if normal.y == 0.0{
            self.pos = Vec2::new(wall_midpoint.x + normal.x*self.radius, self.pos.y);

            if normal.x.signum() != self.direction.x.signum(){
                self.direction.x *= -1.0;
            }
        }
  
    }

    // Triangle Fan
    pub fn get_drawdata(&self) -> Vec<f32>{

        let mut data : Vec<f32> = Vec::new();
        let mut circumference : Vec<Vec2> = Vec::new();

        const DIVISIONS : i32 = 12;
        const OFFSET : f32 = std::f32::consts::PI*2.0 / DIVISIONS as f32;

        for i in 0..DIVISIONS+1{
            let angle = OFFSET*i as f32;
            let vertex = self.pos.plus(&Vec2::new(angle.cos()*self.radius, angle.sin()*self.radius));
            circumference.push(vertex);
        }

        for i in 0..circumference.len()-1{

            data.extend(self.pos.to_array());
            data.extend(self.color.to_array());
            data.extend(circumference[i].to_array());
            data.extend(self.color.to_array());
            data.extend(circumference[i+1].to_array());
            data.extend(self.color.to_array());

        }

        data

    }

    pub fn update(&mut self, dt : f32){

        self.pos = self.pos.plus(&self.direction.get_normalized().mult(self.speed/100.0*dt));

    }

}

impl PartialEq for Projectile {
    fn eq(&self, other: &Self) -> bool {
        self.pos.x == other.pos.x && self.pos.y == other.pos.y && self.direction.x == other.direction.x && self.radius == other.radius
    }
}


impl CollidingBody for Projectile{

    fn get_terrain_intersections( &self, level: &Level) -> enums::CollisionDetectionData {

        let mut min_id: i32 = -1;
        let mut min_distance = 1000.0;
        let mut i: i32 = 0;

        for edge in &level.wall_edge_pool{

            if util::check_grid_segment_circle_collision(&self.pos, self.radius, edge){
                
                let normal = &level.wall_edge_normals[i as usize];

                // Up / Down
                if normal.x == 0.0{

                    if normal.y == -1.0{

                        let distance = (self.pos.y+self.radius - edge.start.y).abs();

                        if distance < min_distance{
                            min_id = i;
                            min_distance = distance;
                        }

                    }
                    else{

                        let distance = (self.pos.y - self.radius - edge.start.y).abs();

                        if distance < min_distance{
                            min_id = i;
                            min_distance = distance;
                        }

                    }


                }

                // Left / Right
                else if normal.y == 0.0{

                    if normal.x == -1.0{

                        let distance = (self.pos.x+self.radius - edge.start.x).abs();

                        if distance < min_distance{
                            min_id = i;
                            min_distance = distance;
                        }


                    }
                    else{

                        let distance = (self.pos.x-self.radius - edge.start.x).abs();

                        if distance < min_distance{
                            min_id = i;
                            min_distance = distance;
                        }


                    }
                }
            }
            i += 1;
        }

        enums::CollisionDetectionData::CircleSegmentCollision(min_id)
    }

    fn resolve_terrain_collisions( &mut self,  level : &Level ) {

        
        // Check for collision
        if let enums::CollisionDetectionData::CircleSegmentCollision(wall_id) = self.get_terrain_intersections(level){

            let mut bounce = false;

            if wall_id != -1 {

                // Update modifiers
                for modifier in &mut self.modifiers{
                    
                    match modifier{

                        enums::ProjectileModifier::Default(default_modifier) =>{
                            self.alive = default_modifier.collide_wall()
                        }

                        enums::ProjectileModifier::Split(split_modifier) => {
                            split_modifier.collide_wall()
                        }

                        enums::ProjectileModifier::Bounce(bounce_modifier) => { 

                            // Projectile kill condition
                            self.alive = bounce_modifier.collide_wall();
                            // Register a bounce to be rectified
                            bounce = true;

                        }
                        _ => {}
                    }
                }

                // Rectify bounce
                if bounce { self.wall_bounce(level, wall_id as usize) }
                
            }

        }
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
        Vec2::new((self.start.x+self.end.x)/2.0,(self.start.y+self.end.y)/2.0)
    }

    pub fn get_length(&self) -> f32{
        self.start.distance_to(&self.end)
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

    benchmark_start : u128,

}

impl Clock{

    pub fn new () -> Clock {

        Clock { 
            
            tick : 0,
            time_at_last_tick : SystemTime::now().duration_since(UNIX_EPOCH).expect("Error Processing Time").as_millis(),
            benchmark_start : 0,
        }
    
    } 

    pub fn start_benchmark ( &mut self ){
        self.benchmark_start = SystemTime::now().duration_since(UNIX_EPOCH).expect("Error Processing Time").as_millis();
    }

    pub fn millis_since_benchmark ( &self ) -> f64{

        let current = SystemTime::now().duration_since(UNIX_EPOCH).expect("Error Processing Time").as_millis();
        let dt = ( current - self.benchmark_start ) as f64;
        dt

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
    pub center : Vec2,

    pub size : Vec2,
    pub edges : [Edge;4], 
    pub speed : f32,

    pub affiliation : enums::Affiliation,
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

        Player { affiliation : enums::Affiliation::Player, pos : pos, size : size, depth : 0.0, texture_id : 5, vel : Vec2::new(0.0,0.0),edges:edges, speed:0.5, center : Vec2::new(0.0, 0.0) }
    }

    pub fn get_perspective( &self ) -> [f32;2]{
        self.pos.plus(&Vec2::new(self.size.x, -self.size.y).mult(0.5)).to_array()
    }

    pub fn get_mouse_buttons( &self, event_pump: &super::render::sdl2::EventPump) -> (bool, bool, bool){
        let mouse_state = sdl2::mouse::MouseState::new(event_pump);
        (mouse_state.left(), mouse_state.middle(), mouse_state.right())
    }

    pub fn get_mouse_position( &self, event_pump : &super::render::sdl2::EventPump, resolution : &[u32;2] ) -> Vec2{
        
        let mouse_state = sdl2::mouse::MouseState::new(event_pump);
        let mouse_coords = Vec2::new(mouse_state.x() as f32, mouse_state.y() as f32);
        let shift = Vec2::new(resolution[0] as f32, resolution[1] as f32).mult(0.5);
        
        mouse_coords.minus(&shift).div_vec2(&Vec2::new(resolution[1] as f32, -1.0*resolution[1] as f32).mult(0.5))
    }

    // pub fn draw(&self, texture_ids : &Vec<u32> ) {

    //     gl::BindTexture(gl::TEXTURE_2D, texture_ids[self.texture_id as usize]);
    //     let vertex_data = self.get_drawdata().data;
    //     gl::BufferData(render::gl::ARRAY_BUFFER,  (vertex_data.len() * std::mem::size_of::<f32>()) as isize, vertex_data.as_ptr().cast(), render::gl::DYNAMIC_DRAW);
    //     gl::DrawArrays(gl::TRIANGLES, 0, (vertex_data.len()/5) as i32); 

    // }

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


        self.center = self.pos.plus(&Vec2::new(self.size.x/2.0, self.size.y/-2.0));
        self.update_hitbox();

    }


}

impl traits::CollidingBody for Player {

    fn get_terrain_intersections(&self, level: &Level) -> enums::CollisionDetectionData{

        let mut transformations : Vec<Vec2> = Vec::new();
        let mut distances : Vec<f32> = Vec::new();

        // Iterate over each wall edge
        for i in 0..level.wall_edge_pool.len() {

            let edge = &level.wall_edge_pool[i];
            let normal = &level.wall_edge_normals[i];

            // Check collision for each edge of the player's hitbox
            let up_midpoint = self.edges[0].get_midpoint();
            let right_midpoint = self.edges[1].get_midpoint();
            let down_midpoint = self.edges[2].get_midpoint();
            let left_midpoint = self.edges[3].get_midpoint();

            // Calculate Vectors to edge for dot prod with edge normals
            let up_to_edge = edge.get_midpoint().minus(&up_midpoint);
            let right_to_edge = edge.get_midpoint().minus(&right_midpoint);
            let down_to_edge = edge.get_midpoint().minus(&down_midpoint);
            let left_to_edge = edge.get_midpoint().minus(&left_midpoint);
            
            let edge_midpoint = edge.get_midpoint();

            // Collision check for player's top edge and wall's bottom edge
            if normal.x == 0.0 && normal.y == -1.0 {
                if up_midpoint.y > edge_midpoint.y && up_midpoint.y < edge_midpoint.y + self.size.y {
                    if self.pos.x > edge.start.x - self.size.x && self.pos.x < edge.end.x {
                        if normal.dot(up_to_edge) > 0.0 {
                            transformations.push(Vec2::new(self.pos.x, edge_midpoint.y));
                            distances.push(up_midpoint.y-edge_midpoint.y)
                        }
                    }
                }
            }

            // Collision check for player's bottom edge and wall's top edge
            else if normal.x == 0.0 && normal.y == 1.0 {
                if down_midpoint.y < edge_midpoint.y && down_midpoint.y > edge_midpoint.y - self.size.y{
                    if self.pos.x > edge.start.x - self.size.x && self.pos.x < edge.end.x {
                        if normal.dot(down_to_edge) > 0.0 {
                            transformations.push(Vec2::new(self.pos.x, edge_midpoint.y+self.size.y));
                            distances.push(edge_midpoint.y-down_midpoint.y);
                        } 
                    }
                }
            }

            // Collision check for player's right edge and wall's left edge
            else if normal.x == -1.0 && normal.y == 0.0{
                if self.pos.y < edge.end.y + self.size.y && self.pos.y > edge.start.y{
                    if right_midpoint.x > edge_midpoint.x && right_midpoint.x < edge_midpoint.x + self.size.x{
                        if normal.dot(right_to_edge) > 0.0 {
                            transformations.push(Vec2::new(edge_midpoint.x - self.size.x, self.pos.y));
                            distances.push(right_midpoint.x - edge_midpoint.x);
                        }    
                    }
                }
            }

            // Collision check for player's left edge and wall's right edge
            else if normal.x == 1.0 && normal.y == 0.0{
                if self.pos.y < edge.end.y + self.size.y && self.pos.y > edge.start.y{
                    if left_midpoint.x < edge_midpoint.x && left_midpoint.x > edge_midpoint.x - self.size.x{
                        if normal.dot(left_to_edge) > 0.0 {
                            transformations.push(Vec2::new(edge_midpoint.x, self.pos.y));
                            distances.push(edge_midpoint.x - left_midpoint.x);
                        }
                    }
                }
            }
        }

    enums::CollisionDetectionData::SegmentSegmentCollision((transformations, distances))

    }



    fn resolve_terrain_collisions(&mut self, level: &Level) {

        // Resolve all collisions in 3 attempts or under otherwise continue
        for x in 0..3{

            // Calculate collisions
            if let enums::CollisionDetectionData::SegmentSegmentCollision( (transformations, distances ) ) = self.get_terrain_intersections(level){

                // Check if any need resolving
                if !transformations.is_empty(){

                    // Resolve best case
                    self.pos = transformations[util::min_value_index_vecf32(&distances)].copy();
                    self.update_hitbox();        

                }

                else{
                    break;
                }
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

    pub pos_last_tick : Vec2,
    pub visibility_polygon : Vec<f32>,


}

impl Light {

    pub fn new( pos : Vec2, color : Vec3, strength : f32, penetration : f32 ) -> Light {

        let mut light_value = color.copy();
        light_value.set_magnitude(strength);
        Light { color : color, pos : pos.copy(), strength : strength, light_value : light_value, penetration : penetration, pos_last_tick : Vec2::new(0.0, 0.0), visibility_polygon : Vec::new() }
    }

    pub fn set_pos( &mut self, pos : &Vec2 ){
        self.pos = pos.copy();
    }

    pub fn update(&mut self){
        self.pos_last_tick = self.pos.copy();
    }

    pub fn copy(&self) -> Light{
        Light::new(self.pos.copy(), self.color.copy(), self.strength, self.penetration)
    }

}


pub struct RangedEnemy{

    pos : Vec2,
    vel : Vec2,
    size : Vec2,
    // edges : [Edge;4],

}

impl RangedEnemy{

    pub fn new( pos : Vec2, vel : Vec2, size : Vec2 ) -> RangedEnemy{

        // let edges = [

        //     Edge::new(pos.copy(), Vec2::new(pos.x + size.x, pos.y)),
        //     Edge::new(Vec2::new()),           
        //     Edge::new(),
        //     Edge::new(),

        // ]

        RangedEnemy { pos : pos, vel : vel, size : size }

    }



}

