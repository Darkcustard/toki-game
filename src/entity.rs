use std::io::Split;

use crate::projectile_modifiers::{BounceModifier, SplitModifier};
use crate::traits::Entity;

use super::object::{Vec2, Vec3, Edge, TextureRenderData};
use super::enums;
use super::procedural::{Level};
use super::traits::CollidingBody;
use super::projectile_modifiers;
use super::utility;





pub struct RangedEnemy{

    pub pos : Vec2,
    pub center : Vec2,
    pub health : f32,
    
    
    pub vel : Vec2,
    pub team : enums::Affiliation,
    
    size : Vec2,
    edges : [Edge;4],
    immunity_cooldown : f32,
    immunity_timer : f32,

    pub fire_timer : f32,
    pub fire_rate : f32,

    pub texture_id : u32,

}

impl RangedEnemy{

    pub fn new( pos : Vec2, size : Vec2, health : f32 ) -> RangedEnemy{

        let edges = [

            Edge::new(pos.copy(), Vec2::new(pos.x + size.x, pos.y)),
            Edge::new(Vec2::new(pos.x + size.x, pos.y - size.y), Vec2::new(pos.x + size.x, pos.y)),           
            Edge::new(Vec2::new(pos.x, pos.y - size.y), Vec2::new(pos.x + size.x, pos.y - size.y)),
            Edge::new(Vec2::new(pos.x, pos.y - size.y), pos.copy()),

        ];

        let center = pos.plus(&Vec2::new(size.x/2.0, size.y/-2.0));

        RangedEnemy {
            fire_rate : 3.0,
            fire_timer : 0.0,
            pos : pos,
            vel : Vec2::new(0.0, 0.0),
            size : size,
            edges : edges,
            texture_id : 2, 
            center : center, 
            team : enums::Affiliation::Enemy, 
            health : health,
            immunity_cooldown : 0.1,
            immunity_timer : 0.0,

        }

    }


    pub fn get_drawdata( &self ) -> TextureRenderData {

        let bl = [self.pos.x, self.pos.y - self.size.y];
        let tl = [self.pos.x, self.pos.y];
        let br = [self.pos.x + self.size.x, self.pos.y - self.size.y];
        let tr = [self.pos.x + self.size.x, self.pos.y];



        let raw = [

            bl[0], bl[1], 1.0, 0.0, 0.0,
            tl[0], tl[1], 1.0, 0.0, 1.0,
            br[0], br[1], 1.0, 1.0, 0.0,
            br[0], br[1], 1.0, 1.0, 0.0,
            tl[0], tl[1], 1.0, 0.0, 1.0,
            tr[0], tr[1], 1.0, 1.0, 1.0,
            
            
            ];


                
        let data = TextureRenderData::new(self.texture_id, raw);
        
        data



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

        // Hit cooldown
        if self.immunity_timer > 0.0{
            self.immunity_timer -= dt;
        }


        // Firing.
        if self.fire_timer > 0.0{
            self.fire_timer -= dt
        }

    }


}

impl Entity for RangedEnemy{

    fn get_vel(&self) -> Vec2 {
        self.vel.copy()
    }

    fn fire(&mut self, event_pump : &crate::render::sdl2::EventPump, resolution : [u32;2], player_pos : Vec2, player_vel : Vec2) -> Projectile {

        self.fire_timer = 1.0/self.fire_rate;
        let direction = player_pos.minus(&self.center).get_normalized();

        Projectile::new(

            self.get_center(),
            direction,
            10.0,
            //rng.gen_range(1.0..1000.0),
            150.0,
            //rng.gen_range(0.005..0.5),
            0.025,
            Vec3::new(1.0, 0.5, 0.5),
            enums::ProjectileLight::None,
            enums::Affiliation::Enemy,
            vec!(
                
                enums::ProjectileModifier::Default(projectile_modifiers::DefaultModifier::new()),
                //enums::ProjectileModifier::Split(SplitModifier::new(1, 50, 0.8, vec!(enums::ProjectileModifier::Default(projectile_modifiers::DefaultModifier::new()),))),
                //enums::ProjectileModifier::Bounce(BounceModifier::new(1)),

                ),
            )

    }

    fn get_fire_timer(&self) -> f32 {
        self.fire_timer
    }

    fn do_damage(&mut self, damage : f32) {
        if self.immunity_timer <= 0.0{
            self.health -= damage;
            self.immunity_timer = self.immunity_cooldown;
        }
    }

    fn set_pos(&mut self, pos : Vec2) {
        self.pos = pos
    }

    fn get_health(&self) -> f32 {
        self.health
    }

    fn get_drawdata(&self) -> TextureRenderData {
        self.get_drawdata()
    }

    fn get_perspective(&self) -> [f32;2] {
        self.pos.plus(&Vec2::new(self.size.x, -self.size.y).mult(0.5)).to_array()
    }

    fn resolve_collisions(&mut self, level : &Level) {
        self.resolve_terrain_collisions(level);
    }

    fn handle_keyboard_inputs(&mut self, event_pump : &crate::render::sdl2::EventPump ) {
        
    }

    fn get_texture_id(&self) -> u32 {
        self.texture_id
    }

    fn get_team(&self) -> enums::Affiliation {
        self.team.copy()
    }

    fn get_edge_data(&self) -> [crate::object::Edge;4] {
        [
            self.edges[0].copy(),
            self.edges[1].copy(),
            self.edges[2].copy(),
            self.edges[3].copy(),
        ]
    }

    fn get_center(&self) -> crate::object::Vec2 {
        self.center.copy()
    }
    
    fn update(&mut self, dt : f32) {
        self.update(dt)
    }

    fn pathfind(&mut self, player_pos : &Vec2, level : &Level, projectiles : &Vec<Projectile>) {
        self.vel = player_pos.minus(&self.center).get_normalized().mult(0.25);
    }
}

impl CollidingBody for RangedEnemy{

    fn resolve_entity_collisions( &mut self, entities : &mut Vec<Box<dyn crate::traits::Entity>>) {
        
    }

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
                            transformations.push(Vec2::new(self.pos.x, edge_midpoint.y+self.size.y+0.001));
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
                    self.pos = transformations[utility::min_value_index_vecf32(&distances)].copy();
                    self.update_hitbox();        

                }

                else{
                    break;
                }
            }
        }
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

    pub fn wall_bounce(&mut self, level : &Level, wall_id : usize) {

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

    fn resolve_entity_collisions( &mut self, entities : &mut Vec<Box<dyn crate::traits::Entity>>) {
        
        // Loop over entities
        'entity_loop: for i in 0..entities.len(){

            let edge_data = entities[i].get_edge_data();

            for edge in edge_data{

                // Collision, handle and break
                if utility::check_grid_segment_circle_collision(&self.pos, self.radius, &edge) && entities[i].get_team() != self.team{

                    // Do damage
                    entities[i].do_damage(self.damage);

                    for modifier in &mut self.modifiers{
                    
                        match modifier{
    
                            enums::ProjectileModifier::Default(default_modifier) =>{
                                self.alive = default_modifier.collide_entity()
                            }
    
                            enums::ProjectileModifier::Split(split_modifier) => {
                                split_modifier.collide_entity()
                            }

                            _ => {}
                        }
                    }

                    break 'entity_loop

                }
            
            }

        }



    }

    fn get_terrain_intersections( &self, level: &Level) -> enums::CollisionDetectionData {

        let mut min_id: i32 = -1;
        let mut min_distance = 1000.0;
        let mut i: i32 = 0;

        for edge in &level.wall_edge_pool{

            if utility::check_grid_segment_circle_collision(&self.pos, self.radius, edge){
                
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



pub struct Player {

    pub pos : Vec2,
    pub vel : Vec2,
    pub center : Vec2,
    pub health : f32,

    pub size : Vec2,
    pub edges : [Edge;4], 
    pub speed : f32,
    immunity_cooldown : f32,
    immunity_timer : f32,

    pub fire_rate : f32,
    pub fire_timer : f32,

    pub team : enums::Affiliation,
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

        Player { 
            fire_rate : 20.0, 
            fire_timer : 0.0, 
            team : enums::Affiliation::Player, 
            health : 100.0, 
            pos : pos, 
            size : size, 
            depth : 0.0, 
            texture_id : 5, 
            vel : Vec2::new(0.0,0.0),
            edges:edges, 
            speed:0.5, 
            center : Vec2::new(0.0, 0.0),
            immunity_cooldown : 0.3,
            immunity_timer : 0.0,
        
         }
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
        self.center = self.pos.plus(&Vec2::new(self.size.x/2.0, self.size.y/-2.0));
        self.update_hitbox();

        // Hit cooldown
        if self.immunity_timer > 0.0{
            self.immunity_timer -= dt;
        }

        // Firing.
        if self.fire_timer > 0.0{
            self.fire_timer -= dt
        }


    }


}

impl CollidingBody for Player {


    fn resolve_entity_collisions( &mut self, entities : &mut Vec<Box<dyn crate::traits::Entity>>) {
        
    }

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
                            transformations.push(Vec2::new(self.pos.x, edge_midpoint.y+self.size.y+0.001));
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
                    self.pos = transformations[utility::min_value_index_vecf32(&distances)].copy();
                    self.update_hitbox();        

                }

                else{
                    break;
                }
            }
        }
    }
}

impl Entity for Player{

    fn get_vel(&self) -> Vec2 {
        self.vel.copy()
    }

    fn set_pos(&mut self, pos : Vec2) {
        self.pos = pos
    }

    fn do_damage(&mut self, damage : f32) {
        if self.immunity_timer <= 0.0{
            self.health -= damage;
            self.immunity_timer = self.immunity_cooldown;
        }
    }

    fn get_fire_timer(&self) -> f32{
        self.fire_timer
    }

    fn fire(&mut self, event_pump : &crate::render::sdl2::EventPump, resolution : [u32;2], player_pos : Vec2, player_vel : Vec2) -> Projectile {

        self.fire_timer = 1.0/self.fire_rate;

        Projectile::new(

            self.get_center(),
            utility::get_mouse_position(event_pump, &resolution),
            10.0,
            //rng.gen_range(1.0..1000.0),
            150.0,
            //rng.gen_range(0.005..0.5),
            0.025,
            Vec3::new(0.0, 1.0, 1.0),
            enums::ProjectileLight::None,
            enums::Affiliation::Player,
            vec!(
                
                enums::ProjectileModifier::Default(projectile_modifiers::DefaultModifier::new()),

                ),
            )

    }

    fn get_health(&self) -> f32 {
        self.health
    }
    fn get_drawdata(&self) -> TextureRenderData {
        self.get_drawdata()
    }


    fn get_perspective(&self) -> [f32;2] {
        self.get_perspective()
    }

    fn resolve_collisions(&mut self, level : &Level) {
        self.resolve_terrain_collisions(level)
    }

    fn handle_keyboard_inputs(&mut self, event_pump : &crate::render::sdl2::EventPump ) {
        self.handle_keyboard_inputs(event_pump)
    }

    fn update(&mut self, dt : f32) {
        self.update(dt)
    }

    fn get_texture_id(&self) -> u32 {
        self.texture_id
    }

    fn pathfind(&mut self, player_pos : &Vec2, level : &Level, projectiles : &Vec<Projectile>) {
        
    }

    fn get_center(&self) -> crate::object::Vec2 {
        self.center.copy()
    }

    fn get_team(&self) -> enums::Affiliation {
        self.team.copy()
    }

    fn get_edge_data(&self) -> [crate::object::Edge;4] {
        [
            self.edges[0].copy(),
            self.edges[1].copy(),
            self.edges[2].copy(),
            self.edges[3].copy(),
        ]
    }

}




