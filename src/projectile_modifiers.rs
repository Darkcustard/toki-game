use std::io::Split;

use super::object;
use super::procedural;
use super::enums;
use super::traits::CollidingBody;

pub struct BounceModifier{

    bounces : i32,

}

impl BounceModifier{
    pub fn new( bounces : i32 ) -> BounceModifier {
        BounceModifier {  bounces : bounces}
    }

    pub fn collide_wall( &mut self ) -> bool{

        self.bounces -= 1;

        if self.bounces < 0{
            false
        }
        else{
            true
        }

    }

    pub fn copy(&self) -> BounceModifier{
        BounceModifier::new(self.bounces)
    }

}


pub struct DefaultModifier{

}

impl DefaultModifier{

    pub fn new() -> DefaultModifier{
        DefaultModifier {}
    }

    pub fn collide_entity( &mut self) -> bool{
        false
    }

    pub fn collide_wall( &mut self ) -> bool{
        false
    }

    pub fn copy(&self) -> DefaultModifier{
        DefaultModifier::new()
    }

}

pub struct SplitModifier{

    pub depth : i32,
    pub fragments : u32,
    pub radius_coeff : f32,
    pub scheduled : bool,
    pub modifiers : Vec<enums::ProjectileModifier>,

}

impl SplitModifier{

    pub fn new( depth : i32, fragments : u32, radius_coeff : f32, modifiers : Vec<enums::ProjectileModifier> ) -> SplitModifier{

        SplitModifier { depth : depth, fragments : fragments, modifiers : modifiers, scheduled : false, radius_coeff:radius_coeff }

    }

    pub fn collide_wall( &mut self ) {

        if self.depth > 0{
            self.scheduled = true;
        }
    }

    pub fn collide_entity( &mut self ){
        if self.depth > 0{
            self.scheduled = true;
        }
    }

    pub fn get_mutated_child_modifiers(&self) -> Vec<enums::ProjectileModifier>{

        let mut new_modifiers : Vec<enums::ProjectileModifier> = Vec::new();

        for modifier in &self.modifiers{
            new_modifiers.push(modifier.copy())
        }

        let mut new_split = self.copy();
        new_split.depth -= 1;
        new_modifiers.push(enums::ProjectileModifier::Split(new_split));

        new_modifiers

    }


    pub fn copy(&self) -> SplitModifier{

        let mut new_modifiers : Vec<enums::ProjectileModifier> = Vec::new();
        
        for modifier in &self.modifiers{
            new_modifiers.push(modifier.copy());
        }

        SplitModifier::new(self.depth, self.fragments,self.radius_coeff, new_modifiers)


    }


}

