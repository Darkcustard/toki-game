use super::procedural::Level;
use super::object::Vec2;
use super::enums;

pub trait CollidingBody {
    fn get_terrain_intersections( &self, level: &Level) -> enums::CollisionDetectionData;
    fn resolve_terrain_collisions( &mut self,  level : &Level );
    //fn resolve_entity_collisions();
}

pub trait CharacterEntity {


        
}