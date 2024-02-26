use super::object;

pub enum Affiliation{
    Player,
    Enemy,
}

pub enum ProjectileLight{
    None,
    Light(object::Light),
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
    CircleSegmentCollision(Vec<bool>),


}

