use super::procedural::Level;
use super::object::Vec2;

pub trait CollidingBody {
    fn get_terrain_intersections( &self, level: &Level) -> (Vec<Vec2>, Vec<f32>);
    fn resolve_terrain_collisions( &mut self,  level : &Level );
}