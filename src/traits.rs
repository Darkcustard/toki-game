use crate::entity::Projectile;
use crate::object::TextureRenderData;
use crate::object::Vec2;

use super::procedural::Level;
use super::object;
use super::enums;

pub trait CollidingBody {
    fn get_terrain_intersections( &self, level: &Level) -> enums::CollisionDetectionData;
    fn resolve_terrain_collisions( &mut self,  level : &Level );
    fn resolve_entity_collisions( &mut self, entities : &mut Vec<Box<dyn Entity>>);
}

pub trait Entity {
    fn get_team(&self) -> enums::Affiliation;
    fn get_edge_data(&self) -> [object::Edge;4];
    fn get_center(&self) -> object::Vec2;
    fn get_texture_id(&self) -> u32;
    fn get_perspective(&self) -> [f32;2];
    fn get_drawdata(&self) -> TextureRenderData;
    fn get_health(&self) -> f32;
    fn get_fire_timer(&self) -> f32;
    fn get_vel(&self) -> Vec2;

    fn set_pos(&mut self, pos : Vec2);

    fn do_damage(&mut self, damage : f32);

    fn fire(&mut self, event_pump : &super::render::sdl2::EventPump, resolution : [u32;2], player_pos : Vec2, player_vel : Vec2) -> Projectile;
    fn pathfind(&mut self, player_pos : &Vec2, level : &Level, projectiles : &Vec<Projectile>);
    fn update(&mut self, dt : f32);
    fn handle_keyboard_inputs(&mut self, event_pump : &super::render::sdl2::EventPump );
    fn resolve_collisions(&mut self, level : &Level);
    
}