
use super::object;
use super::projectile_modifiers::{BounceModifier, DefaultModifier, SplitModifier};


pub enum Affiliation{
    Player,
    Enemy,
}

impl Affiliation{

    pub fn copy(&self) -> Affiliation{
        match self{
            Affiliation::Player => {Affiliation::Player}
            Affiliation::Enemy => {Affiliation::Enemy}
        }
    }

}

impl PartialEq for Affiliation {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Affiliation::Player, Affiliation::Player) => true,
            (Affiliation::Enemy, Affiliation::Enemy) => true,
            _ => false,
        }
    }
}

pub enum ProjectileLight{
    None,
    Light(object::Light),
}

impl ProjectileLight{

    pub fn copy(&self) -> ProjectileLight{
        match self{
            ProjectileLight::None => {ProjectileLight::None}
            ProjectileLight::Light(light) => {ProjectileLight::Light(light.copy())}
        }
    }

}



pub enum EntityLight{
    None,
    Light(object::Light),
}

pub enum IntersectionResult {
    Invalid,
    Valid(object::Vec2),

}
pub enum CollisionDetectionData {
    SegmentSegmentCollision((Vec<object::Vec2>, Vec<f32>)),
    CircleSegmentCollision(i32), // Wall ID
}

pub enum ProjectileModifier{

    Bounce(BounceModifier),
    Default(DefaultModifier),
    Split(SplitModifier)

}


impl ProjectileModifier{

    pub fn copy(&self) -> ProjectileModifier{
        match self{

            ProjectileModifier::Bounce(modifier) => {ProjectileModifier::Bounce(modifier.copy())}
            ProjectileModifier::Default(modifier) => {ProjectileModifier::Default(modifier.copy())}
            ProjectileModifier::Split(modifier) => {ProjectileModifier::Split(modifier.copy())}

        
        }
    }


}
